use crate::helpers::*;
use crate::ids::OAKHAME_RANGER_BRING_BACK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Oakhame Ranger: {T}: Creatures you control get +1/+1 until end of turn.
// // Bring Back: Create two 1/1 white Human creature tokens. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OAKHAME_RANGER_BRING_BACK,
        "Oakhame Ranger",
        "{G/W}{G/W}{G/W}{G/W}",
        &["Elf", "Knight", "Ranger"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{T}: Creatures you control get +1/+1 until end of turn."),
    )
    .with_adventure(
        CardDefinition::sorcery(
            OAKHAME_RANGER_BRING_BACK,
            "Bring Back",
            "{G/W}{G/W}{G/W}{G/W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::create_tokens(token("eld", token_ids::HUMAN_1_1_WHITE), 2),
        ),
    )
}
