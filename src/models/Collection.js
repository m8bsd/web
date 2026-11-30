import axios from 'axios';
import { Eventing } from './Eventing.js';

export class Collection {
  constructor(rootUrl, deserialize) {
    this.rootUrl = rootUrl;
    this.deserialize = deserialize;
    this.models = [];
    this.events = new Eventing();
  }

  get on() {
    return this.events.on;
  }

  get trigger() {
    return this.events.trigger;
  }

  fetch() {
    axios.get(this.rootUrl).then(response => {
      response.data.forEach(value => {
        this.models.push(this.deserialize(value));
      });

      this.trigger('change');
    });
  }
}
