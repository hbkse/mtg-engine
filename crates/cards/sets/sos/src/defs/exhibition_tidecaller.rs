use crate::helpers::*;
use crate::ids::EXHIBITION_TIDECALLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Exhibition Tidecaller: Opus — Whenever you cast an instant or sorcery spell, target player mills three cards. If five or more mana was spent to cast that spell, that player mills ten cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXHIBITION_TIDECALLER, "Exhibition Tidecaller", "{U}", &["Djinn", "Wizard"], 0, 2)
        .with_ability(
            Ability::triggered(you_cast_instant_or_sorcery(), vec![TargetSpec::player()], {
                let mill = |n: i32| Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(n),
                };
                Effect::if_else(five_or_more_mana_spent(Objects::Triggering), mill(10), mill(3))
            })
            .with_text("Opus — Whenever you cast an instant or sorcery spell, target player mills three cards. If five or more mana was spent to cast that spell, that player mills ten cards instead."),
        )
}
