use crate::helpers::*;
use crate::ids::NOBLE_BANNERET;
use mtg_engine_core::card::CardDefinition;

// Noble Banneret: Draft this card face up.
// As you draft a creature card, you may reveal it, note its name, then turn this card face down.
// As long as you control one or more creatures with a name you noted for cards named Noble Banneret, this creature and those creatures get +1/+1 and have lifelink.
pub fn card() -> CardDefinition {
    // No name was noted as it was drafted, so "As long as you control one or
    // more creatures with a name you noted for cards named Noble Banneret, this
    // creature and those creatures get +1/+1 and have lifelink" never applies.
    CardDefinition::creature(
        NOBLE_BANNERET,
        "Noble Banneret",
        "{2}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(refers_to_the_draft())
}
