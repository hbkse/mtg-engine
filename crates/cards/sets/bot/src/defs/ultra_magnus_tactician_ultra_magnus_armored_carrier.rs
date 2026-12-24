use crate::helpers::*;
use crate::ids::ULTRA_MAGNUS_TACTICIAN_ULTRA_MAGNUS_ARMORED_CARRIER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Ultra Magnus, Tactician: More Than Meets the Eye {2}{R}{G}{W} (You may cast this card converted for {2}{R}{G}{W}.)
// Ward {2}
// Whenever Ultra Magnus attacks, you may put an artifact creature card from your hand onto the battlefield tapped and attacking. If you do, convert Ultra Magnus at end of combat.
// Ultra Magnus, Armored Carrier: Living metal (During your turn, this Vehicle is also a creature.)
// Haste
// Formidable — Whenever Ultra Magnus attacks, attacking creatures you control gain indestructible until end of turn. If those creatures have total power 8 or greater, convert Ultra Magnus.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTRA_MAGNUS_TACTICIAN_ULTRA_MAGNUS_ARMORED_CARRIER,
        "Ultra Magnus, Tactician",
        "{4}{R}{G}{W}",
        &["Robot"],
        7,
        7,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{2}{R}{G}{W}"))
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                // "You may": choosing none puts nothing onto the
                // battlefield.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Creature)
                        .with(Predicate::Type(vec![CardType::Artifact])),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                }
                .named("entered"),
                // Rule 508.4: it was never declared as an attacker.
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("entered"),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                    },
                    Effect::delayed(DelayedAt::EndOfCombat, Effect::Convert(Objects::This)),
                ),
            ]),
        )
        .with_text("Whenever Ultra Magnus attacks, you may put an artifact creature card from your hand onto the battlefield tapped and attacking. If you do, convert Ultra Magnus at end of combat."),
    )
    .with_back_face(
        CardDefinition::artifact(
            ULTRA_MAGNUS_TACTICIAN_ULTRA_MAGNUS_ARMORED_CARRIER,
            "Ultra Magnus, Armored Carrier",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 7)
        .with_color_indicator(&[Color::Red, Color::Green, Color::White])
        .with_ability(Ability::living_metal())
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control().attacking()),
                        Keyword::Indestructible,
                    ),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Aggregate {
                                over: Objects::Matching(creatures_you_control().attacking()),
                                what: Aggregate::TotalPower,
                            },
                            n: 8,
                        },
                        Effect::Convert(Objects::This),
                    ),
                ]),
            )
            .with_text("Formidable — Whenever Ultra Magnus attacks, attacking creatures you control gain indestructible until end of turn. If those creatures have total power 8 or greater, convert Ultra Magnus."),
        ),
    )
}
