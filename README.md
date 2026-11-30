# web

A simple client-side web framework built from scratch in JavaScript. It's demonstrated with a small app that manages user data.

This is a JavaScript conversion of the TypeScript project [m8bsd/web](https://github.com/m8bsd/web).

## Features

- **Models** with attributes, events and REST syncing, built by composition
- **Collections** that load a list from a server and turn each item into a model
- **Views** that re-render when their model changes, with DOM event binding and nested regions
- **Collection views** that render one item per model

## Project structure

```
.
├── index.html            # Page with the #root element
├── db.json               # Sample data for json-server
├── package.json
└── src
    ├── index.js          # Entry point: loads and lists users
    ├── models
    │   ├── ApiSync.js    # GET, POST and PUT requests (axios)
    │   ├── Attributes.js # Stores model data
    │   ├── Collection.js # List of models
    │   ├── Eventing.js   # Event subscription and triggering
    │   ├── Model.js      # Combines attributes, events and sync
    │   └── User.js       # User model
    └── views
        ├── View.js           # Base view
        ├── CollectionView.js # Base list view
        ├── UserList.js       # List of users
        ├── UserShow.js       # User details
        ├── UserForm.js       # Edit form
        └── UserEdit.js       # Details and form together
```

## Getting started

You need Node.js and npm. `json-server` (mock REST API) and Parcel (bundler) aren't listed in `package.json`, so install them separately. These commands use Parcel 1, published as `parcel-bundler`, which is no longer maintained:

```bash
npm install
npm install -g json-server parcel-bundler
```

Run each of these in its own terminal:

```bash
npm run start:db      # API at http://localhost:3000
npm run start:parcel  # App, usually at http://localhost:1234
```

> These startup commands haven't been tested with the JavaScript version. If you use Parcel 2, change the script tag in `index.html` to `<script type="module" src="./src/index.js"></script>`.

Saving a user changes `db.json`.

## Usage

### Models

```js
import { User } from './models/User.js';

const user = User.buildUser({ id: 1 });

user.on('change', () => console.log(user.get('name')));
user.on('save', () => console.log('Saved'));
user.on('error', () => console.log('Save failed'));

user.fetch();                // load by id
user.set({ name: 'Alice' }); // update and trigger "change"
user.save();                 // PUT if there is an id, otherwise POST
```

`fetch()` and `save()` are asynchronous and don't return promises. In real code, wait for the `change` event after `fetch()` before editing or saving.

### Collections

```js
import { User } from './models/User.js';

const users = User.buildUserCollection();

users.on('change', () => console.log(users.models));
users.fetch();
```

Each call to `fetch()` adds to `users.models`; it doesn't replace the existing items.

### Views

Extend `View` and define `template()`. The view re-renders when its model changes.

```js
import { View } from './View.js';

export class UserGreeting extends View {
  template() {
    return `
      <div>
        <p>Age: ${Number(this.model.get('age'))}</p>
        <button class="set-age">Set Random Age</button>
      </div>
    `;
  }

  eventsMap() {
    return {
      'click:.set-age': () => this.model.setRandomAge()
    };
  }
}
```

```js
new UserGreeting(document.getElementById('root'), user).render();
```

| Method | Purpose |
| --- | --- |
| `template()` | Returns the view's HTML (required) |
| `eventsMap()` | Maps `'event:selector'` to a handler. The selector can't contain a colon |
| `regionsMap()` | Maps region names to selectors; matches are stored in `this.regions` |
| `onRender()` | Runs after events and regions are set up, before the HTML is added to the page |

To render a list, extend `CollectionView` and define `renderItem(model, itemParent)`. See `UserList.js`. To nest views, see `UserEdit.js`.

## Known limitations

- **XSS risk:** `UserShow` and `UserForm` insert user names into HTML without escaping them. Don't use them with untrusted data until this is fixed. The same applies to any `template()` that includes such data.
- `UserEdit` creates new child views on every redraw without removing old listeners.
- `Collection.fetch()` and `Model.fetch()` don't handle failed requests.
- `ApiSync.save()` treats an `id` of `0` as missing.
- The API address `http://localhost:3000/users` is hard-coded in `index.js` and `User.js`.

## License

[MIT](LICENSE) © 2025 Michael
