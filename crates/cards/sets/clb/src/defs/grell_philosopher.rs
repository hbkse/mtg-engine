use crate::ids::GRELL_PHILOSOPHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grell Philosopher: Aberrant Tinkering — When this creature enters and at the beginning of your upkeep, each Horror you control gains all activated abilities of target artifact an opponent controls until end of turn. You may spend blue mana as though it were mana of any color to activate those abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRELL_PHILOSOPHER, "Grell Philosopher", "{2}{U}", &["Horror", "Wizard"], 1, 4).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )],
            // Rules 613.1f / 611.2c / 609.4b.
            Effect::GainActivatedAbilities {
                what: Objects::Matching(ObjectFilter::permanent().subtype("Horror").you_control()),
                from: Objects::Target(0),
                any_color_from: Some(Color::Blue),
            },
        )
        .with_text("Aberrant Tinkering — When this creature enters and at the beginning of your upkeep, each Horror you control gains all activated abilities of target artifact an opponent controls until end of turn. You may spend blue mana as though it were mana of any color to activate those abilities."),
    )
}
