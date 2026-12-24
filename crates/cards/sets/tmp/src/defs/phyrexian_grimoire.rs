use crate::helpers::*;
use crate::ids::PHYREXIAN_GRIMOIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Phyrexian Grimoire: {4}, {T}: Target opponent chooses one of the top two cards of your graveyard. Exile that card and put the other one into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_GRIMOIRE, "Phyrexian Grimoire", "{3}")
        .with_subtypes(&["Book"])
        // Rule 404.2: the two cards with fewer than two others above them.
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::call(
                        "top two",
                        Objects::Matching(ObjectFilter::card_in_graveyard().you_control().with(
                            Predicate::Not(Box::new(Predicate::AmountForItAtLeast {
                                amount: Box::new(Amount::Quantity {
                                    of: Objects::Affected,
                                    what: Quantity::CardsAboveIt(ObjectFilter::card_in_graveyard()),
                                }),
                                min: 2,
                            })),
                        )),
                    ),
                    Effect::choose_objects(
                        PlayerRef::Target(0),
                        ObjectFilter::card_in_graveyard().among(Objects::named("top two")),
                        1,
                    )
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")),
                    Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .among(Objects::named("top two"))
                            .other_than(Objects::named("chosen")),
                    )),
                ]),
            )
            .with_text("{4}, {T}: Target opponent chooses one of the top two cards of your graveyard. Exile that card and put the other one into your hand."),
        )
}
