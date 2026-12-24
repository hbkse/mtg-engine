use crate::helpers::*;
use crate::ids::TEMPT_WITH_MAYHEM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tempt with Mayhem: Tempting offer — Choose target instant or sorcery spell. Each opponent may copy that spell and may choose new targets for the copy they control. You copy that spell once plus an additional time for each opponent who copied the spell this way. You may choose new targets for the copies you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEMPT_WITH_MAYHEM, "Tempt with Mayhem", "{1}{R}{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::CopySpellBy {
                                spell: Objects::Target(0),
                                copier: PlayerRef::ThatPlayer,
                            },
                            Effect::call("copied", Objects::Target(0)),
                        ])),
                    }),
                }),
            },
            Effect::copy_spell(0).times(Amount::Plus(Box::new(Amount::named("copied")), 1)),
        ]),
    )
}
