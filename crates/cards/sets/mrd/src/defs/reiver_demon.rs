use crate::ids::REIVER_DEMON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Reiver Demon: Flying
// When this creature enters, if you cast it from your hand, destroy all nonartifact, nonblack creatures. They can't be regenerated.
pub fn card() -> CardDefinition {
    let victims = ObjectFilter::creature()
        .not_type(CardType::Artifact)
        .not_color(Color::Black);
    CardDefinition::creature(REIVER_DEMON, "Reiver Demon", "{4}{B}{B}{B}{B}", &["Demon"], 6, 6)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered_if(Trigger::this_enters(), Condition::CastFromHand, vec![], Effect::destroy_no_regeneration(Objects::Matching(victims))).with_text("When this creature enters, if you cast it from your hand, destroy all nonartifact, nonblack creatures. They can't be regenerated."))
}
