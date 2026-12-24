use crate::ids::PYRE_RHYMER_MOLTEN_TIDE;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::{DelayedAt, TapsForMana};
use mtg_engine_core::target::ObjectFilter;

// Pyre Rhymer: Prowess. This creature enters prepared.
// // Molten Tide: Until end of turn, whenever you tap a Mountain for mana, add an additional {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYRE_RHYMER_MOLTEN_TIDE,
        "Pyre Rhymer",
        "{1}{R}{R}",
        &["Elemental", "Sorcerer"],
        3,
        3,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::instant(PYRE_RHYMER_MOLTEN_TIDE, "Molten Tide", "{R}").spell(
            vec![],
            Effect::Delayed {
                at: DelayedAt::TapsForManaThisTurn(TapsForMana {
                    who: Who::You,
                    what: ObjectFilter::permanent().subtype("Mountain"),
                }),
                effect: Box::new(Effect::add_mana(ManaType::Red)),
                targets: vec![],
                this_turn: false,
            },
        ),
    )
}
