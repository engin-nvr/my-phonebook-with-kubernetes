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


def find_persons(keyword):
    rows = run_query(
        'SELECT name, number FROM phonebook WHERE name LIKE %s',
        (f'%{keyword.strip()}%',),
    )
    persons = [{'name': name.strip().title(), 'number': number} for name, number in rows]
    return persons or [{'name': 'No Result', 'number': 'No Result'}]


# /result is the path used by the Ingress.
@app.route('/', methods=['GET', 'POST'])
@app.route('/result', methods=['GET', 'POST'])
def find_records():
    if request.method == 'POST':
        keyword = request.form['username']
        return render_template('index.html', persons=find_persons(keyword), keyword=keyword, show_result=True)
    return render_template('index.html', show_result=False)
