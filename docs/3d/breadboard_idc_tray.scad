inner_len = 166.5;
inner_width = 56.0;
board_height = 9.5;
wall = 2.4;
floor = 2.0;
rim = 1.0;
ribbon_slot_width = 54.0;
ribbon_slot_depth = 7.0;

outer_len = inner_len + 2 * wall;
outer_width = inner_width + 2 * wall;
total_height = floor + board_height + rim;
eps = 0.01;

difference() {
    cube([outer_len, outer_width, total_height]);

    translate([wall, wall, floor])
        cube([inner_len, inner_width, total_height]);

    translate([(outer_len - ribbon_slot_width) / 2, -eps, total_height - ribbon_slot_depth])
        cube([ribbon_slot_width, wall + 2 * eps, ribbon_slot_depth + eps]);
}
