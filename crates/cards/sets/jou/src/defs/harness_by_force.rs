use crate::helpers::*;
use crate::ids::HARNESS_BY_FORCE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Harness by Force: Strive — This spell costs {2}{R} more to cast for each target beyond the first.
// Gain control of any number of target creatures until end of turn. Untap those creatures. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARNESS_BY_FORCE, "Harness by Force", "{1}{R}{R}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{2}{R}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::EachTarget,
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::EachTarget),
                Effect::gain_keyword(Objects::EachTarget, Keyword::Haste),
            ]),
        )
}
