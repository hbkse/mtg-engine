use crate::helpers::*;
use crate::ids::TAMIYO_FIELD_RESEARCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Tamiyo, Field Researcher: +1: Choose up to two target creatures. Until your next turn, whenever either of those creatures deals combat damage, you draw a card.
// −2: Tap up to two target nonland permanents. They don't untap during their controller's next untap step.
// −7: Draw three cards. You get an emblem with "You may cast spells from your hand without paying their mana costs."
pub fn card() -> CardDefinition {
    // Rule 603.7c: "either of those creatures" are the targets, fixed as the
    // delayed trigger is created.
    let either = || {
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with(Predicate::IsTarget(0)),
            ObjectFilter::permanent().with(Predicate::IsTarget(1)),
        ])
    };
    CardDefinition::planeswalker(
        TAMIYO_FIELD_RESEARCHER,
        "Tamiyo, Field Researcher",
        "{1}{G}{W}{U}",
        "Tamiyo",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Delayed {
                at: DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::On(
                    EventFilter::new(EventKind::SourceDealtDamage)
                        .source(either())
                        .with(EventPredicate::Combat(true)),
                ))),
                effect: Box::new(Effect::draw(1)),
                targets: vec![],
                this_turn: false,
            },
        )
        .with_text("+1: Choose up to two target creatures. Until your next turn, whenever either of those creatures deals combat damage, you draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(nonland_permanent()).up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ]),
        )
        .with_text("−2: Tap up to two target nonland permanents. They don't untap during their controller's next untap step."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::MayPlay {
                        exiled_instead_of_graveyard: false,
                        filter: ObjectFilter::card_in_hand().you_control(),
                        cast_only: true,
                        free: true,
                        once_per_type: false,
                        condition: None,
                        additional_costs: vec![],
                        life_for_mana_value: false,
                    })],
                },
            ]),
        )
        .with_text("−7: Draw three cards. You get an emblem with \"You may cast spells from your hand without paying their mana costs.\""),
    )
}
