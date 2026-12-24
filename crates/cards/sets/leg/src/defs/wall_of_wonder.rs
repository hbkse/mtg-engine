use crate::helpers::*;
use crate::ids::WALL_OF_WONDER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wall of Wonder: Defender (This creature can't attack.)
// {2}{U}{U}: This creature gets +4/-4 until end of turn and can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_WONDER, "Wall of Wonder", "{2}{U}{U}", &["Wall"], 1, 5)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}{U}")],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(4, -4),
                    // Rule 702.3b.
                    Effect::gain_ability(
                        Objects::This,
                        Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                            filter: ObjectFilter::attached_self(),
                        }),
                    ),
                ]),
            )
            .with_text("{2}{U}{U}: This creature gets +4/-4 until end of turn and can attack this turn as though it didn't have defender."),
        )
}
