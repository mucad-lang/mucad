# Create new µcad file

Before we design any geometry, we use the `mucad` command line tool to create a new µcad project:

```sh
mucad create lego_brick
```

This will create a file `lego_brick.µcad`.

Let's open this file in VSCode:

```mu,create
// mucad generated file

sketch YourSketch( /* your building plan */ ) {
    // your code
}

// create YourSketch
YourSketch();
```

We can export the file using the following command:

```sh
mucad export lego_brick
```

Nothing will be exported because the sketch does not contain any output geometry.
Therefore, let's add some!
