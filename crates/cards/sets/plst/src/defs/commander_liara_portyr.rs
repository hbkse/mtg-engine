use crate::helpers::*;
use crate::ids::COMMANDER_LIARA_PORTYR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Commander Liara Portyr: Whenever you attack, spells you cast from exile this turn cost {X} less to cast, where X is the number of players being attacked. Exile the top X cards of your library. Until end of turn, you may cast spells from among those exiled cards.
pub fn card() -> CardDefinition {
    let players_attacked = || Amount::CountPlayers {
        players: PlayerRef::EachPlayer,
        condition: Box::new(one_exists(
            ObjectFilter::creature().attacking_player(ControllerFilter::ThatPlayer),
        )),
    };
    CardDefinition::creature(COMMANDER_LIARA_PORTYR, "Commander Liara Portyr", "{3}{R}{W}", &["Human", "Soldier"], 5, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::seq(vec![
                    // Rule 608.2h: X is fixed as this resolves.
                    Effect::grant_player_abilities(vec![Ability::Static(
                        StaticAbility::CostReductionBy {
                            spells: ObjectFilter::spell().cast_from(FilterZone::Exile),
                            amount: players_attacked(),
                        },
                    )]),
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(players_attacked()),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: true,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("Whenever you attack, spells you cast from exile this turn cost {X} less to cast, where X is the number of players being attacked. Exile the top X cards of your library. Until end of turn, you may cast spells from among those exiled cards."),
        )
}
