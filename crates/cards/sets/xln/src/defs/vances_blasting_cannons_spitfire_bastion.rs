use crate::helpers::*;
use crate::ids::VANCES_BLASTING_CANNONS_SPITFIRE_BASTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Vance's Blasting Cannons: At the beginning of your upkeep, exile the top card of your library. If it's a nonland card, you may cast that card this turn.
// Whenever you cast your third spell in a turn, you may transform Vance's Blasting Cannons.
// // Spitfire Bastion: (Transforms from Vance's Blasting Cannons.)
// {T}: Add {R}.
// {2}{R}, {T}: Spitfire Bastion deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        VANCES_BLASTING_CANNONS_SPITFIRE_BASTION,
        "Vance's Blasting Cannons",
        "{3}{R}",
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    },
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms::default(),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, exile the top card of your library. If it's a nonland card, you may cast that card this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 3),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Transform(Objects::This)),
            },
        )
        .with_text("Whenever you cast your third spell in a turn, you may transform Vance's Blasting Cannons."),
    )
    .with_back_face(
        CardDefinition::land(
            VANCES_BLASTING_CANNONS_SPITFIRE_BASTION,
            "Spitfire Bastion",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("{2}{R}, {T}: Spitfire Bastion deals 3 damage to any target."),
        ),
    )
}
