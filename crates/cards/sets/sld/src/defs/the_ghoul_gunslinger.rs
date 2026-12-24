use crate::helpers::*;
use crate::ids::THE_GHOUL_GUNSLINGER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// The Ghoul, Gunslinger: First strike
// Whenever The Ghoul or another nontoken Zombie or Mutant you control dies, target player gets two rad counters. If that player is you, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_GHOUL_GUNSLINGER, "The Ghoul, Gunslinger", "{1}{B}{B}", &["Zombie", "Mutant", "Rogue"], 2, 3)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            // "Nontoken" qualifies only the others: a token copy of The Ghoul
            // triggers its own ability.
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .any_of(vec![
                            ObjectFilter::permanent().subtype("Zombie"),
                            ObjectFilter::permanent().subtype("Mutant"),
                        ])
                        .you_control()
                        .token(false)
                        .other(),
                ])),
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::rad_counters(PlayerRef::Target(0), 2),
                    Effect::when(
                        Condition::SamePlayer(PlayerRef::Target(0), PlayerRef::Controller),
                        Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
                    ),
                ]),
            )
            .with_text("Whenever The Ghoul or another nontoken Zombie or Mutant you control dies, target player gets two rad counters. If that player is you, create a Treasure token."),
        )
}
