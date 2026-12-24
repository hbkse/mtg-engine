use crate::ids::KOKUSHO_THE_EVENING_STAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Kokusho, the Evening Star: Flying
// When Kokusho dies, each opponent loses 5 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOKUSHO_THE_EVENING_STAR, "Kokusho, the Evening Star", "{4}{B}{B}", &["Dragon", "Spirit"], 5, 5)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_dies(), vec![], Effect::seq(vec![Effect::LoseLife { player: PlayerRef::EachOpponent, amount: Amount::Fixed(5) }.named("life"), Effect::GainLife { player: PlayerRef::Controller, amount: Amount::named("life") }])).with_text("When Kokusho dies, each opponent loses 5 life. You gain life equal to the life lost this way."))
}
