import { Model } from './Model.js';
import { Attributes } from './Attributes.js';
import { ApiSync } from './ApiSync.js';
import { Eventing } from './Eventing.js';
import { Collection } from './Collection.js';

/**
 * @typedef {{ id?: number, name?: string, age?: number }} UserProps
 */

const rootUrl = 'http://localhost:3000/users';

export class User extends Model {
  /** @param {UserProps} attrs */
  static buildUser(attrs) {
    return new User(
      new Attributes(attrs),
      new Eventing(),
      new ApiSync(rootUrl)
    );
  }

  static buildUserCollection() {
    return new Collection(rootUrl, json => User.buildUser(json));
  }

  setRandomAge() {
    const age = Math.round(Math.random() * 100);
    this.set({ age });
  }
}
