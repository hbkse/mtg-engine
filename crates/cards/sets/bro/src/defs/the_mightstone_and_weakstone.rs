use crate::helpers::*;
use crate::ids::{THE_MIGHTSTONE_AND_WEAKSTONE, URZA_LORD_PROTECTOR, URZA_PLANESWALKER};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::TargetSpec;

// The Mightstone and Weakstone: When The Mightstone and Weakstone enters, choose one —
// • Draw two cards.
// • Target creature gets -5/-5 until end of turn.
// {T}: Add {C}{C}. This mana can't be spent to cast nonartifact spells.
// (Melds with Urza, Lord Protector.)
// The meld reminder text is not rules text; the meld pair is card data
// (rule 713.1): Urza's ability melds them.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        THE_MIGHTSTONE_AND_WEAKSTONE,
        "The Mightstone and Weakstone",
        "{5}",
    )
    .legendary()
    .with_subtypes(&["Powerstone"])
    .melds_with(URZA_LORD_PROTECTOR, URZA_PLANESWALKER)
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::draw(2)),
                (
                    vec![TargetSpec::creature()],
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::Fixed(-5),
                        toughness: Amount::Fixed(-5),
                    },
                ),
            ],
            false,
        )
        .with_text("When The Mightstone and Weakstone enters, choose one —\n• Draw two cards.\n• Target creature gets -5/-5 until end of turn."),
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Colorless]),
        // Rule 106.6.
        restriction: Some(ManaRestriction::cant_cast_nonartifact_spells()),
        rider: None,
        persistent: false,
    }))
}
