use crate::helpers::*;
use crate::ids::THEATER_OF_HORRORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Theater of Horrors: At the beginning of your upkeep, exile the top card of your library.
// During your turn, if an opponent lost life this turn, you may play lands and cast spells from among cards exiled with this enchantment.
// {3}{R}: This enchantment deals 1 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THEATER_OF_HORRORS, "Theater of Horrors", "{1}{B}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("At the beginning of your upkeep, exile the top card of your library."),
        )
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_exile().exiled_with_source(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::opponent_lost_life_this_turn(),
            ])),
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{R}")],
                vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Player(ControllerFilter::Opponent),
                    TargetFilter::Object(
                        ObjectFilter::permanent().with_type(CardType::Planeswalker),
                    ),
                ]))],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text(
                "{3}{R}: This enchantment deals 1 damage to target opponent or planeswalker.",
            ),
        )
}
