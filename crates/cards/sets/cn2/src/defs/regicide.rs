use crate::ids::REGICIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Regicide: Reveal this card as you draft it. The player to your right chooses a color, you choose another color, then the player to your left chooses a third color.
// Destroy target creature that's one or more of the colors chosen as you drafted cards named Regicide.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft, so no color was chosen as it was
    // drafted: no creature is one of those colors, and it can't be cast.
    CardDefinition::instant(REGICIDE, "Regicide", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with(Predicate::Color(vec![])),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
