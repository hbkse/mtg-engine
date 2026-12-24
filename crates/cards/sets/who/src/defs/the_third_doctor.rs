use crate::helpers::*;
use crate::ids::THE_THIRD_DOCTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// The Third Doctor: Trample
// The Third Doctor gets +1/+1 for each noncreature token you control.
// When The Third Doctor enters, create your choice of a Clue token, a Food token, or a Treasure token.
pub fn card() -> CardDefinition {
    let noncreature_tokens = || {
        count(
            ObjectFilter::permanent()
                .not_type(CardType::Creature)
                .token(true)
                .you_control(),
        )
    };
    let make = |id| Effect::create_tokens(token("who", id), 1);
    CardDefinition::creature(THE_THIRD_DOCTOR, "The Third Doctor", "{2}{G}{U}", &["Time Lord", "Doctor"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: noncreature_tokens(),
            toughness: noncreature_tokens(),
        }))
        .with_ability(
            Ability::when_enters(Effect::ChoiceOf(vec![
                make(token_ids::CLUE),
                make(token_ids::FOOD),
                make(token_ids::TREASURE),
            ]))
            .with_text("When The Third Doctor enters, create your choice of a Clue token, a Food token, or a Treasure token."),
        )
}
