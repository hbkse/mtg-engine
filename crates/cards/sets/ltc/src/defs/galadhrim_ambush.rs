use crate::helpers::*;
use crate::ids::GALADHRIM_AMBUSH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Galadhrim Ambush: Create X 1/1 green Elf Warrior creature tokens, where X is the number of attacking creatures.
// Prevent all combat damage that would be dealt this turn by non-Elf creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALADHRIM_AMBUSH, "Galadhrim Ambush", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ltc", token_ids::ELF_WARRIOR_1_1_GREEN),
                count(ObjectFilter::creature().attacking()),
            ),
            // Rules 615.1a, 611.2c: whichever creatures aren't Elves as the
            // damage would be dealt.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: Some(ObjectFilter::creature().not_subtype("Elf")),
                amount: Default::default(),
                then: None,
            })]),
        ]),
    )
}
