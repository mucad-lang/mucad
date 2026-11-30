# Workbench Types

The workbench types are `sketch`, `part` and `op`.

<!-- TODO -->

## Output

The models of the statements without name are the output of a workbench: a sketch must output
2D models, a part 3D models. Named statements and properties are no output, and the output of
operations is not checked.

```mu,workbench_outputs
sketch A() {
    std::geo2d::Circle(radius = 1mm);
}

part B() {
    std::geo3d::Sphere(radius = 1mm);
}

sketch C() {
    {
        std::geo2d::Circle(radius = 1mm);
    }
}

part D() {
    c = std::geo2d::Circle(radius = 1mm);
}

sketch E() {
    c = {
        std::geo3d::Sphere(radius = 1mm);
    };
}

sketch F() {
    prop c = {
        std::geo3d::Sphere(radius = 1mm);
    };
}

sketch G() {
    {
        c = std::geo3d::Sphere(radius = 1mm);
    }
}

sketch H() {
    std::print("x");
}

op o() {
    std::geo3d::Sphere(radius = 1mm);
}
```

```mu,workbench_output_errors
sketch A() {
    std::geo3d::Sphere(radius = 1mm); // error: A sketch must output a Model(2D), not a Model(3D)
}

part B() {
    std::geo2d::Circle(radius = 1mm); // error: A part must output a Model(3D), not a Model(2D)
}

sketch C() {}

part D() {
    C(); // error: A part must output a Model(3D), not a Model(2D)
}

sketch E() {
    1mm; // error: A sketch must output a Model(2D), not a Length
}

sketch F() {
    {
        {
            std::geo3d::Sphere(radius = 1mm); // error: A sketch must output a Model(2D), not a
                                              // Model(3D)
        }
    }
}

sketch G() {
    if true {
        std::geo2d::Circle(radius = 1mm);
    } else {
        std::geo3d::Sphere(radius = 1mm); // error: A sketch must output a Model(2D), not a
                                          // Model(3D)
    }
}
```
