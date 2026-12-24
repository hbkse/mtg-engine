use crate::helpers::*;
use crate::ids::PAIN_SUFFERING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pain // Suffering
// Pain ({B}, Sorcery): Target player discards a card.
// Suffering ({3}{R}, Sorcery): Destroy target land.
pub fn card() -> CardDefinition {
    let id = PAIN_SUFFERING;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Pain", "{B}").spell(
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        ),
        CardDefinition::sorcery(id, "Suffering", "{3}{R}").spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
