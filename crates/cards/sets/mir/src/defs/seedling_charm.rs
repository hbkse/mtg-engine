use crate::ids::SEEDLING_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seedling Charm: Choose one —
// • Return target Aura attached to a creature to its owner's hand.
// • Regenerate target green creature.
// • Target creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEEDLING_CHARM, "Seedling Charm", "{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::creature()),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Green),
            )],
            Effect::regenerate(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ),
    ])
}
