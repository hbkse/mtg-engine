use crate::helpers::*;
use crate::ids::CLOUD_EX_SOLDIER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cloud, Ex-SOLDIER: Haste
// When Cloud enters, attach up to one target Equipment you control to it.
// Whenever Cloud attacks, draw a card for each equipped attacking creature you control. Then if Cloud has power 7 or greater, create two Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOUD_EX_SOLDIER, "Cloud, Ex-SOLDIER", "{2}{R}{G}{W}", &["Human", "Soldier", "Mercenary"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control())
                        .optional(),
                ],
                Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::Matching(ObjectFilter::attached_self()),
                },
            )
            .with_text("When Cloud enters, attach up to one target Equipment you control to it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: count(creatures_you_control().equipped(true).attacking()),
                    },
                    // Rule 608.2h: as it is then, or last was.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Power,
                            },
                            n: 7,
                        },
                        Effect::create_tokens(token("fic", token_ids::TREASURE), 2),
                    ),
                ]),
            )
            .with_text("Whenever Cloud attacks, draw a card for each equipped attacking creature you control. Then if Cloud has power 7 or greater, create two Treasure tokens."),
        )
}
