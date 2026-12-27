use super::*;

macro_tests!(
	parser_test_fail,
	(
		gh_21_wrong_loop_terminator,
		"{{for i in [1, 2, 3]}}{{i}}{{end}}",
		&["unclosed for loop", "line 1", "{{done}}"]
	),
	(
		gh_21_unclosed_inner_loop,
		"header\n{{for i in [1]}}\n{{while true}}\n{{i}}",
		&["unclosed while loop", "opened on line 3", "{{done}}"]
	),
	(
		gh_21_unclosed_outer_loop,
		"header\n{{for i in [1]}}\n{{while false}}{{done}}",
		&["unclosed for loop", "opened on line 2", "{{done}}"]
	)
);

#[test]
fn gh_21_end_is_a_valid_variable() {
	let mut osmia = Osmia::default();
	let result = osmia.run_code("{{for end in [1, 2]}}{{end}}{{done}}");
	assert_eq!(result.unwrap(), "12");
}
