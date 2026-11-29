hl.curve("overshot", {type = "bezier", points = {{0.05, 0.9}, {0.1, 1.3}} })

hl.animation({ leaf = "windows", enabled = true, speed = 1, bezier = "default", style = "popin" })
hl.animation({ leaf = "layers", enabled = true, speed = 0.5, bezier = "default", style = "popin" })

hl.animation({
    leaf = "workspaces",
    enabled = true,
    speed = 1,
    bezier = "overshot",
    spring = "default",
    style = "slidefadevert"
})