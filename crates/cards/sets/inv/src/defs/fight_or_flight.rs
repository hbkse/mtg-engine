use crate::ids::FIGHT_OR_FLIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Fight or Flight: At the beginning of combat on each opponent's turn, separate all creatures that player controls into two piles. Only creatures in the pile of their choice can attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIGHT_OR_FLIGHT, "Fight or Flight", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Opponent),
            vec![],
            Effect::seq(vec![
                Effect::separate_piles(
                    CardSource::Matching(ObjectFilter::creature().triggering_player_controls()),
                    PlayerRef::Triggering,
                    CardDestination::Stay,
                    CardDestination::Stay,
                ).named("pile"),
                // Rule 611.2c (ruling): every creature not in the chosen
                // pile can't attack, ones that arrive later included.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature().other_than(Objects::named("pile")),
                    restriction: Restriction::CantAttack,
                })]),
            ]),
        )
        .with_text("At the beginning of combat on each opponent's turn, separate all creatures that player controls into two piles. Only creatures in the pile of their choice can attack this turn."),
    )
}
