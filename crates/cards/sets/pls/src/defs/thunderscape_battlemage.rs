use crate::ids::THUNDERSCAPE_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thunderscape Battlemage: Kicker {1}{B} and/or {G} (You may pay an additional {1}{B} and/or {G} as you cast this spell.)
// When this creature enters, if it was kicked with its {1}{B} kicker, target player discards two cards.
// When this creature enters, if it was kicked with its {G} kicker, destroy target enchantment.
// Rule 702.33f: each "kicked with its [A] kicker" ability is linked to that kicker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THUNDERSCAPE_BATTLEMAGE, "Thunderscape Battlemage", "{2}{R}", &["Human", "Wizard"], 2, 2)
        .with_ability(Ability::kicker("{1}{B}"))
        .with_ability(Ability::kicker("{G}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::KickedWith(0),
                vec![TargetSpec::player()],
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(2)),
                },
            )
            .with_text("When this creature enters, if it was kicked with its {1}{B} kicker, target player discards two cards."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::KickedWith(1),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, if it was kicked with its {G} kicker, destroy target enchantment."),
        )
}
