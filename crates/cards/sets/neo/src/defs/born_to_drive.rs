use crate::helpers::*;
use crate::ids::BORN_TO_DRIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Born to Drive: Enchant artifact or creature
// As long as enchanted permanent is a creature, it gets +1/+1 for each creature and/or Vehicle you control.
// Channel — {2}{W}, Discard this card: Create two 1/1 colorless Pilot creature tokens with "This token crews Vehicles as though its power were 2 greater."
pub fn card() -> CardDefinition {
    let each = || count(creature_or_vehicle().you_control());
    CardDefinition::aura(
        BORN_TO_DRIVE,
        "Born to Drive",
        "{2}{W}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::creature(),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: each(),
            toughness: each(),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::DiscardThis],
            vec![],
            Effect::create_tokens(
                token(
                    "neo",
                    token_ids::PILOT_1_1_COLORLESS_THIS_CREATURE_CREWS_VEHICLES,
                ),
                2,
            ),
        )
        .with_text("Channel — {2}{W}, Discard this card: Create two 1/1 colorless Pilot creature tokens with \"This token crews Vehicles as though its power were 2 greater.\""),
    )
}
