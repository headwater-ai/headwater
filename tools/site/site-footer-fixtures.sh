#!/bin/sh
# What holds `tools/site/check-site-footer.sh`.
#
# The footer assertion is an absence check. It must state how many served pages
# it read: an empty walk has no forbidden strings, but it has not checked a site.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/site/check-site-footer.sh"
minimum_pages=2

if [ ! -f "$tool" ]; then
    echo "no checker at \`tools/site/check-site-footer.sh\`." >&2
    exit 1
fi

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

# report NAME EXPECTED-STATUS ACTUAL-STATUS REQUIRED-TEXT OUTPUT-FILE
report() {
    name=$1
    want=$2
    got=$3
    text=$4
    output=$5
    if [ "$want" = "$got" ] && grep -qF -- "$text" "$output"; then
        passed=$((passed + 1))
        echo "  ok    $name"
    else
        failed=$((failed + 1))
        echo "  FAIL  $name"
    fi
}

run() {
    HEADWATER_SITE_FOOTER_MINIMUM_PAGES=$minimum_pages "$tool" "$1" >"$scratch/out" 2>"$scratch/err"
    echo $?
}

page() {
    mkdir -p "$(dirname "$1/$2")"
    printf '<html><body>%s</body></html>\n' "$3" >"$1/$2"
}

echo "the passing population"
good="$scratch/good"
page "$good" index.html 'Headwater'
page "$good" docs/index.html 'A governed corpus'
status=$(run "$good")
report "a clean nonempty population passes" 0 "$status" "0 forbidden footer strings out of 2 served HTML pages" "$scratch/out"

echo "the forbidden footer"
footer="$scratch/footer"
page "$footer" index.html 'Documentation built with MkDocs'
page "$footer" docs/index.html 'A governed corpus'
status=$(run "$footer")
report "a planted footer fails and names its page" 1 "$status" "index.html" "$scratch/err"

echo "the empty population"
empty="$scratch/empty"
mkdir -p "$empty"
status=$(run "$empty")
report "an empty directory fails for the denominator" 2 "$status" "denominator is 0" "$scratch/err"

# The shared footer reaches a reader before any page that defines a term, so
# three words of this repository stay out of it (#2782). The words are read in
# the text between the markers and not in the links, because `/obligations/` is
# the address of a shelf. `refresh-site-tokens.sh --check` holds each copy to
# this source.
#
# own_words FILE prints each such word that the footer shows, then the number
# of text lines it read.
own_words() {
    sed -n '/<!-- headwater:footer -->/,/<!-- headwater:footer end -->/p' "$1" |
        sed 's/<[^>]*>//g' | grep '[^[:space:]]' >"$scratch/text"
    grep -oiE 'taxonom(y|ies)|corpus|corpora|obligations?' "$scratch/text"
    echo "$(grep -c . "$scratch/text") lines of footer text read"
}

echo "the words of the shared footer"
source="$root/tools/site/site-footer.html"
own_words "$source" >"$scratch/words"
status=$(($(grep -c . "$scratch/words") - 1))
report "the footer shows none of the three words" 0 "$status" "lines of footer text read" "$scratch/words"
lines=$(grep -c . "$scratch/text")
report "  and the text it read is not empty" yes "$([ "$lines" -ge 10 ] && echo yes || echo no)" "Decision records" "$scratch/text"
sed 's/>Known gaps and owed work</>Obligations</' "$source" >"$scratch/words.html"
own_words "$scratch/words.html" >"$scratch/words"
report "  a footer that shows one of them is refused" 2 "$(grep -c . "$scratch/words")" "Obligations" "$scratch/words"

echo "$passed passed; $failed failed"
[ "$failed" -eq 0 ]
