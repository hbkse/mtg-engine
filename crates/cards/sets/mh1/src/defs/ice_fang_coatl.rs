use crate::helpers::*;
use crate::ids::ICE_FANG_COATL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ice-Fang Coatl: Flash
// Flying
// When this creature enters, draw a card.
// This creature has deathtouch as long as you control at least three other snow permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ICE_FANG_COATL, "Ice-Fang Coatl", "{G}{U}", &["Snake"], 1, 1)
        .with_supertype(Supertype::Snow)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
        .with_ability(Ability::as_long_as(
            control_at_least(
                ObjectFilter::permanent().supertype(Supertype::Snow).other(),
                3,
            ),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
            },
        ))
}
