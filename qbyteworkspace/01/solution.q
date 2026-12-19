/ Day 1: multiply the three most common IDs
ids: "J"$read0 `:input.txt;          / read lines as long integers
ids: ids where not null ids;         / drop blank lines
counts: count each group ids;        / id -> number of occurrences
top3: 3#key desc counts;             / three most common ids
show prd top3;                       / multiply them
exit 0
