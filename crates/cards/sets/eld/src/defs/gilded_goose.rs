use crate::helpers::*;
use crate::ids::GILDED_GOOSE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Gilded Goose: Flying
// When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {1}{G}, {T}: Create a Food token.
// {T}, Sacrifice a Food: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GILDED_GOOSE, "Gilded Goose", "{G}", &["Bird"], 0, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("eld", token_ids::FOOD), 1))
                .with_text("When this creature enters, create a Food token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("eld", token_ids::FOOD), 1),
            )
            .with_text("{1}{G}, {T}: Create a Food token."),
        )
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control()),
            ],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
