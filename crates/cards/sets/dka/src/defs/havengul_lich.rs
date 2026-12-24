use crate::helpers::*;
use crate::ids::HAVENGUL_LICH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Havengul Lich: {1}: You may cast target creature card in a graveyard this turn. When you cast it this turn, this creature gains all activated abilities of that card until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAVENGUL_LICH,
        "Havengul Lich",
        "{3}{U}{B}",
        &["Zombie", "Wizard"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                // Rule 601.3: a permission to cast it, with its costs paid
                // and its timing followed.
                Effect::MayPlay {
                    what: Objects::Target(0),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
                // Rules 603.7c / 400.7h: "when you cast it this turn" finds
                // the spell the card becomes (rules 613.1f, 607.5: its
                // abilities).
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(ObjectFilter::spell().with(Predicate::IsTarget(0))),
                    effect: Box::new(Effect::GainActivatedAbilities {
                        what: Objects::This,
                        from: Objects::Triggering,
                        any_color_from: None,
                    }),
                    targets: vec![],
                    this_turn: true,
                },
            ]),
        )
        .with_text("{1}: You may cast target creature card in a graveyard this turn. When you cast it this turn, this creature gains all activated abilities of that card until end of turn."),
    )
}
