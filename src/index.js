import { UserList } from './views/UserList.js';
import { Collection } from './models/Collection.js';
import { User } from './models/User.js';

const users = new Collection('http://localhost:3000/users', json => {
  return User.buildUser(json);
});

users.on('change', () => {
  const root = document.getElementById('root');

  if (root) {
    new UserList(root, users).render();
  }
});

users.fetch();
