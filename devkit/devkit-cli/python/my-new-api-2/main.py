from fastapi import FastAPI

app = FastAPI(title="my-new-api-2")

@app.get("/")
def read_root():
    return {"message": "Hello from my-new-api-2!"}