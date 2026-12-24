use crate::ids::BRAINSPOIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brainspoil: Destroy target creature that isn't enchanted. It can't be regenerated.
// Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRAINSPOIL, "Brainspoil", "{3}{B}{B}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().enchanted(false),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_ability(Ability::transmute("{1}{B}{B}"))
}
