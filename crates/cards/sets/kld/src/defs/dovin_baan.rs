use crate::ids::DOVIN_BAAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dovin Baan: +1: Until your next turn, up to one target creature gets -3/-0 and its activated abilities can't be activated.
// −1: You gain 2 life and draw a card.
// −7: You get an emblem with "Your opponents can't untap more than two permanents during their untap steps."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(DOVIN_BAAN, "Dovin Baan", "{2}{W}{U}", "Dovin", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature().optional()],
                Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                    Effect::pump(0, -3, 0),
                    Effect::restrict(
                        Objects::Target(0),
                        Restriction::abilities_cant_be_activated(),
                    ),
                ]))),
            )
            .with_text("+1: Until your next turn, up to one target creature gets -3/-0 and its activated abilities can't be activated."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::draw(1)]),
            )
            .with_text("−1: You gain 2 life and draw a card."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::UntapLimit {
                        who: Who::Opponent,
                        filter: ObjectFilter::permanent(),
                        max: 2,
                    })],
                },
            )
            .with_text("−7: You get an emblem with \"Your opponents can't untap more than two permanents during their untap steps.\""),
        )
}
