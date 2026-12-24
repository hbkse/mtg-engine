use crate::helpers::*;
use crate::ids::NIVIX_CYCLOPS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nivix Cyclops: Defender
// Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn and can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIVIX_CYCLOPS, "Nivix Cyclops", "{1}{U}{R}", &["Cyclops"], 1, 4).with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(3, 0),
                    Effect::gain_ability(
                        Objects::This,
                        Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                            filter: ObjectFilter::attached_self(),
                        }),
                    ),
                ]),
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn and can attack this turn as though it didn't have defender."),
        )
}
