protocol HostProtocol:
    name: str

mixin ExtraMixin:
    extra: str = "ok"

    check:
        len(extra) > 0, "extra too short"

schema Base:
    name: str

    check:
        len(name) > 1, "name too short"
        len(name) > 2, "name still short"

schema Child(Base):
    mixin [ExtraMixin]
    age: int

    check:
        age > 0, "age must be positive"

schema S0:
    a0: str
    b0?: int

    check:
        len(a0) > 0, "a0 too short (0)"
        len(a0) > 1, "a0 too short (1)"
        len(a0) > 2, "a0 too short (2)"
        len(a0) > 3, "a0 too short (3)"
        len(a0) > 4, "a0 too short (4)"
        len(a0) > 5, "a0 too short (5)"

schema S1:
    a1: str

    check:
        len(a1) > 0, "a1 too short (0)"
        len(a1) > 1, "a1 too short (1)"

rule NameRule:
    True, "kept for validation"
