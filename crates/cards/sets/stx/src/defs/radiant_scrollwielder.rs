use crate::helpers::*;
use crate::ids::RADIANT_SCROLLWIELDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::turn::Step;

// Radiant Scrollwielder: Instant and sorcery spells you control have lifelink.
// At the beginning of your upkeep, exile an instant or sorcery card at random from your graveyard. You may cast it this turn. If a spell cast this way would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RADIANT_SCROLLWIELDER, "Radiant Scrollwielder", "{2}{R}{W}", &["Dwarf", "Cleric"], 2, 4)
        .with_ability(Ability::grant(
            instant_or_sorcery_spell().you_control(),
            Keyword::Lifelink,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
                        filter: instant_or_sorcery_in_your_graveyard(),
                        count: 1,
                    }.named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            exiled_instead_of_graveyard: true,
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, exile an instant or sorcery card at random from your graveyard. You may cast it this turn. If a spell cast this way would be put into your graveyard, exile it instead."),
        )
}
