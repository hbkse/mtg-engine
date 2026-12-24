use crate::helpers::spent_two;
use crate::ids::VIBRANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vibrance: When this creature enters, if {R}{R} was spent to cast it, this creature deals 3 damage to any target.
// When this creature enters, if {G}{G} was spent to cast it, search your library for a land card, reveal it, put it into your hand, then shuffle. You gain 2 life.
// Evoke {R/G}{R/G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIBRANCE,
        "Vibrance",
        "{3}{R/G}{R/G}",
        &["Elemental", "Incarnation"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::Red),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("When this creature enters, if {R}{R} was spent to cast it, this creature deals 3 damage to any target."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::Green),
            vec![],
            Effect::seq(vec![
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
                Effect::gain_life(2),
            ]),
        )
        .with_text("When this creature enters, if {G}{G} was spent to cast it, search your library for a land card, reveal it, put it into your hand, then shuffle. You gain 2 life."),
    )
    .evoke("{R/G}{R/G}")
}
