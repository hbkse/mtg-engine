use crate::helpers::*;
use crate::ids::PRACTICED_OFFENSE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Practiced Offense: Put a +1/+1 counter on each creature target player controls. Target creature gains your choice of double strike or lifelink until end of turn.
// Flashback {1}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRACTICED_OFFENSE, "Practiced Offense", "{2}{W}")
        .with_ability(Ability::flashback("{1}{W}"))
        .spell(
            vec![TargetSpec::player(), TargetSpec::creature().separate_word()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Matching(
                    ObjectFilter::creature().controlled_by_target(0),
                )),
                Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::Target(1), DoubleStrike),
                    Effect::gain_keyword(Objects::Target(1), Lifelink),
                ]),
            ]),
        )
}
