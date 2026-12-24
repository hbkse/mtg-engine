use crate::helpers::*;
use crate::ids::CYCLONUS_THE_SABOTEUR_CYCLONUS_CYBERTRONIAN_FIGHTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cyclonus, the Saboteur: More Than Meets the Eye {5}{U}{B} (You may cast this card converted for {5}{U}{B}.)
// Flying
// Whenever Cyclonus deals combat damage to a player, it connives. Then if Cyclonus's power is 5 or greater, convert it. (To have a creature connive, draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// Cyclonus, Cybertronian Fighter: Living metal (During your turn, this Vehicle is also a creature.)
// Flying
// Whenever Cyclonus deals combat damage to a player, convert it. If you do, there is an additional beginning phase after this phase. (The beginning phase includes the untap, upkeep, and draw steps.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYCLONUS_THE_SABOTEUR_CYCLONUS_CYBERTRONIAN_FIGHTER,
        "Cyclonus, the Saboteur",
        "{2}{U}{B}",
        &["Robot"],
        2,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{5}{U}{B}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::connive(),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                        n: 5,
                    },
                    Effect::Convert(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever Cyclonus deals combat damage to a player, it connives. Then if Cyclonus's power is 5 or greater, convert it."),
    )
    .with_back_face(
        CardDefinition::artifact(
            CYCLONUS_THE_SABOTEUR_CYCLONUS_CYBERTRONIAN_FIGHTER,
            "Cyclonus, Cybertronian Fighter",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_color_indicator(&[Color::Blue, Color::Black])
        .with_ability(Ability::living_metal())
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::Convert(Objects::This).named("converted"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("converted"),
                            filter: ObjectFilter::in_zone(FilterZone::Any),
                        },
                        Effect::AdditionalBeginningPhase,
                    ),
                ]),
            )
            .with_text("Whenever Cyclonus deals combat damage to a player, convert it. If you do, there is an additional beginning phase after this phase."),
        ),
    )
}
