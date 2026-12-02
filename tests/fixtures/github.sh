#!/bin/sh
set -eu

ROOT="${PUBLICATION_FIXTURE:?}"
COMMIT=0123456789012345678901234567890123456789
DIGEST=ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad

printf '%s\n' "$*" >> "$ROOT/calls"

STATE=
IFS= read -r STATE < "$ROOT/state" || :

fail() {
    printf '%s\n' "$*" >&2
    exit 1
}

if [ -f "$ROOT/api-failure" ]; then
    fail "Simulated GitHub failure"
fi

if [ "$1" = api ]; then
    shift
    ENDPOINT=

    for ARG in "$@"; do
        ENDPOINT="$ARG"
    done

    case "$ENDPOINT" in
        repos/test/repository)
            if [ -f "$ROOT/read-only" ]; then
                printf '%s\n' \
                    '{"full_name":"test/repository","permissions":{"push":false}}'
            else
                printf '%s\n' \
                    '{"full_name":"test/repository","permissions":{"push":true}}'
            fi
            ;;

        repos/test/repository/commits/*)
            printf '{"sha":"%s"}\n' "$COMMIT"
            ;;

        repos/test/repository/immutable-releases)
            printf '%s\n' '{"enabled":true}'
            ;;

        repos/test/repository/git/matching-refs/tags/)
            if [ -f "$ROOT/wrong-tag" ]; then
                printf '%s\n' \
                    '[[{"ref":"refs/tags/1.0.0","object":{"type":"commit","sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}}]]'
            elif [ "$STATE" = complete ]; then
                printf '[[{"ref":"refs/tags/1.0.0","object":{"type":"commit","sha":"%s"}}]]\n' "$COMMIT"
            else
                printf '%s\n' '[[]]'
            fi
            ;;

        'repos/test/repository/releases?per_page=100')
            case "$STATE" in
                absent)
                    printf '%s\n' '[[]]'
                    ;;
                draft)
                    printf '[[{"id":1,"tag_name":"1.0.0","target_commitish":"%s","draft":true,"prerelease":false,"immutable":false}]]\n' "$COMMIT"
                    ;;
                complete)
                    printf '[[{"id":1,"tag_name":"1.0.0","target_commitish":"%s","draft":false,"prerelease":false,"immutable":true}]]\n' "$COMMIT"
                    ;;
                mutable)
                    printf '[[{"id":1,"tag_name":"1.0.0","target_commitish":"%s","draft":false,"prerelease":false,"immutable":false}]]\n' "$COMMIT"
                    ;;
                *)
                    fail "Unexpected fixture state"
                    ;;
            esac
            ;;

        'repos/test/repository/releases/1/assets?per_page=100')
            if [ -f "$ROOT/unexpected-asset" ]; then
                printf '[[{"name":"unexpected.bin","state":"uploaded","digest":"sha256:%s"}]]\n' "$DIGEST"
            elif [ -f "$ROOT/wrong-digest" ]; then
                printf '%s\n' \
                    '[[{"name":"artifact.bin","state":"uploaded","digest":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]]'
            elif [ -f "$ROOT/uploaded" ]; then
                printf '[[{"name":"artifact.bin","state":"uploaded","digest":"sha256:%s"}]]\n' "$DIGEST"
            else
                printf '%s\n' '[[]]'
            fi
            ;;

        *)
            fail "Unexpected API endpoint: $ENDPOINT"
            ;;
    esac

    exit 0
fi

[ "$1" = release ] || fail "Unexpected command"

case "$2" in
    create)
        [ "$STATE" = absent ] || fail "Release already exists"
        printf '%s' draft > "$ROOT/state"
        ;;

    upload)
        [ "$STATE" = draft ] || fail "Not a draft"
        [ ! -f "$ROOT/uploaded" ] || fail "Duplicate upload"
        [ ! -f "$ROOT/upload-failure" ] || fail "Upload failed"
        [ -f "$4" ] || fail "Missing upload file"

        CONTENT=
        IFS= read -r CONTENT < "$4" || :
        [ "$CONTENT" = abc ] || fail "Unexpected artifact"

        : > "$ROOT/uploaded"
        ;;

    edit)
        [ "$STATE" = draft ] || fail "Not a draft"
        [ -f "$ROOT/uploaded" ] || fail "Missing uploaded asset"
        [ ! -f "$ROOT/finalization-failure" ] \
            || fail "Finalization failed"

        printf '%s' complete > "$ROOT/state"
        ;;

    *)
        fail "Unexpected release command"
        ;;
esac
