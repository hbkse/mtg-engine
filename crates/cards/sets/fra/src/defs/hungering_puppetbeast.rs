use crate::helpers::*;
use crate::ids::HUNGERING_PUPPETBEAST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hungering Puppetbeast: When this creature enters, create a Heartwood token. (It's a red and green artifact with "{T}: Add {R} or {G}.")
// {1}, Sacrifice another artifact: Put a +1/+1 counter on this creature. It gains your choice of trample, hexproof, or haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNGERING_PUPPETBEAST,
        "Hungering Puppetbeast",
        "{3}{G}{G}",
        &["Beast", "Construct"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("fra", token_ids::HEARTWOOD), 1))
            .with_text("When this creature enters, create a Heartwood token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                plus_one(Objects::This, 1),
                Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::This, Trample),
                    Effect::gain_keyword(Objects::This, Hexproof),
                    Effect::gain_keyword(Objects::This, Haste),
                ]),
            ]),
        )
        .with_text("{1}, Sacrifice another artifact: Put a +1/+1 counter on this creature. It gains your choice of trample, hexproof, or haste until end of turn."),
    )
}
