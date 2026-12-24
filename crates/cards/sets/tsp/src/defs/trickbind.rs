use crate::ids::TRICKBIND;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Trickbind: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Counter target activated or triggered ability. If a permanent's ability is countered this way, activated abilities of that permanent can't be activated this turn. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRICKBIND, "Trickbind", "{1}{U}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::stack_ability()],
            Effect::seq(vec![
                Effect::counter(0),
                Effect::restrict(
                    Objects::CounteredAbilitySources,
                    Restriction::abilities_cant_be_activated(),
                ),
            ]),
        )
}
