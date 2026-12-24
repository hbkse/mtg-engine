use crate::helpers::*;
use crate::ids::FORSAKEN_CITY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Forsaken City: This land doesn't untap during your untap step.
// At the beginning of your upkeep, you may exile a card from your hand. If you do, untap this land.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(FORSAKEN_CITY, "Forsaken City")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand().you_own(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("chosen"),
                            filter: ObjectFilter::card_in_hand(),
                        },
                        Effect::seq(vec![
                            Effect::exile(Objects::named("chosen")),
                            Effect::Untap(Objects::This),
                        ]),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, you may exile a card from your hand. If you do, untap this land."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
