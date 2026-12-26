import os

import pymysql
from flask import Flask, render_template, request

app = Flask(__name__)


def run_query(sql, args=()):
    connection = pymysql.connect(
        host=os.environ['MYSQL_DATABASE_HOST'],
        user=os.environ['MYSQL_USER'],
        password=os.environ['MYSQL_PASSWORD'],
        database=os.environ['MYSQL_DATABASE'],
        autocommit=True,
    )
    with connection, connection.cursor() as cursor:
        cursor.execute(sql, args)
        return cursor.fetchall()


def init_phonebook_db():
    run_query("""
    CREATE TABLE IF NOT EXISTS phonebook(
    id INT NOT NULL AUTO_INCREMENT,
    name VARCHAR(100) NOT NULL,
    number VARCHAR(100) NOT NULL,
    PRIMARY KEY (id)
    ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci
    """)


def find_person(name):
    rows = run_query('SELECT id, name FROM phonebook WHERE name = %s LIMIT 1', (name.strip().lower(),))
    return rows[0] if rows else None


def insert_person(name, number):
    row = find_person(name)
    if row is not None:
        return f'Person with name {row[1].title()} already exists.'
    run_query('INSERT INTO phonebook (name, number) VALUES (%s, %s)', (name.strip().lower(), number))
    return f'Person {name.strip().title()} added to Phonebook successfully'


def update_person(name, number):
    row = find_person(name)
    if row is None:
        return f'Person with name {name.strip().title()} does not exist.'
    run_query('UPDATE phonebook SET number = %s WHERE id = %s', (number, row[0]))
    return f'Phone record of {name.strip().title()} is updated successfully'


def delete_person(name):
    row = find_person(name)
    if row is None:
        return f'Person with name {name.strip().title()} does not exist, no need to delete.'
    run_query('DELETE FROM phonebook WHERE id = %s', (row[0],))
    return f'Phone record of {name.strip().title()} is deleted from the phonebook successfully'


def name_error(name):
    if not name.strip():
        return 'Invalid input: Name can not be empty'
    if len(name.strip()) > 100:
        return 'Invalid input: Name can not be longer than 100 characters'
    return None


def number_error(number):
    if not number.strip():
        return 'Invalid input: Phone number can not be empty'
    if not number.isdecimal():
        return 'Invalid input: Phone number should be in numeric format'
    if len(number) > 100:
        return 'Invalid input: Phone number can not be longer than 100 digits'
    return None


@app.route('/add', methods=['GET', 'POST'])
def add_record():
    if request.method == 'GET':
        return render_template('add-update.html', action_name='save')
    name, number = request.form['username'], request.form['phonenumber']
    error = name_error(name) or number_error(number)
    if not error and name.strip().isdecimal():
        error = 'Invalid input: Name of person should be text'
    if error:
        return render_template('add-update.html', not_valid=True, message=error, action_name='save')
    return render_template('add-update.html', show_result=True, result=insert_person(name, number), action_name='save')


@app.route('/update', methods=['GET', 'POST'])
def update_record():
    if request.method == 'GET':
        return render_template('add-update.html', action_name='update')
    name, number = request.form['username'], request.form['phonenumber']
    error = name_error(name) or number_error(number)
    if error:
        return render_template('add-update.html', not_valid=True, message=error, action_name='update')
    return render_template('add-update.html', show_result=True, result=update_person(name, number), action_name='update')


@app.route('/delete', methods=['GET', 'POST'])
def delete_record():
    if request.method == 'GET':
        return render_template('delete.html')
    name = request.form['username']
    error = name_error(name)
    if error:
        return render_template('delete.html', not_valid=True, message=error)
    return render_template('delete.html', show_result=True, result=delete_person(name))


@app.route('/')
def index():
    return render_template('index.html')


# Exits when MySQL is not ready yet, Kubernetes restarts the container.
init_phonebook_db()
