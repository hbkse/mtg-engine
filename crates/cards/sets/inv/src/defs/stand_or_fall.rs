use crate::helpers::*;
use crate::ids::STAND_OR_FALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Stand or Fall: At the beginning of combat on your turn, for each defending player, separate all creatures that player controls into two piles and that player chooses one. Only creatures in the chosen piles can block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STAND_OR_FALL, "Stand or Fall", "{3}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                // Rule 506.2: in a two-player game the opponent is the
                // defending player.
                Effect::separate_piles(
                    CardSource::Matching(opponents_creatures()),
                    PlayerRef::EachOpponent,
                    CardDestination::Stay,
                    CardDestination::Stay,
                ).named("pile"),
                // Rule 611.2c: every other creature, ones that arrive later
                // included.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature().other_than(Objects::named("pile")),
                    restriction: Restriction::CantBlock,
                })]),
            ]),
        )
        .with_text("At the beginning of combat on your turn, for each defending player, separate all creatures that player controls into two piles and that player chooses one. Only creatures in the chosen piles can block this turn."),
    )
}
