use crate::ids::HELIODS_EMISSARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heliod's Emissary: Bestow {6}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Whenever this creature or enchanted creature attacks, tap target creature an opponent controls.
// Enchanted creature gets +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HELIODS_EMISSARY, "Heliod's Emissary", "{3}{W}", &["Elk"], 3, 3)
        .also_type(CardType::Enchantment)
        .bestow("{6}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::attacks(ObjectFilter::attached())]),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Whenever this creature or enchanted creature attacks, tap target creature an opponent controls."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
