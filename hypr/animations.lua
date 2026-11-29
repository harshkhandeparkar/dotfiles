hl.curve("overshot", {type = "bezier", points = {{0, 0.95}, {0.6, 1}} })

hl.animation({ leaf = "windows", enabled = true, speed = 1, bezier = "default", style = "popin" })
hl.animation({ leaf = "layers", enabled = true, speed = 1, bezier = "default", style = "popin" })

hl.animation({
    leaf = "workspaces",
    enabled = true,
    speed = 1,
    bezier = "overshot",
    style = "slidefadevert"
})