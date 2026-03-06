create schema if not exists vow;

set search_path = vow, public;

create extension if not exists pgcrypto;
create extension if not exists postgis;
