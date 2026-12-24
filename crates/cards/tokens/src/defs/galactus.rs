use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

/// "Galactus, a legendary 16/16 black Elder Alien creature token with
/// flying, trample, and 'Whenever Galactus attacks, destroy target land.'"
pub fn token() -> CardDefinition {
    creature("Galactus", &[Color::Black], &["Elder", "Alien"], 16, 16)
        .legendary()
        .with_keywords(&[Flying, Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Destroy(mtg_engine_core::effect::Objects::Target(0)),
            )
            .with_text("Whenever Galactus attacks, destroy target land."),
        )
}
