use crate::helpers::*;
use crate::ids::TWISTED_RIDDLEKEEPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Twisted Riddlekeeper: Emerge {5}{C}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, tap up to two target permanents. Put a stun counter on each of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(TWISTED_RIDDLEKEEPER, "Twisted Riddlekeeper", "{8}", &["Eldrazi", "Sphinx"], 5, 5)
        .with_ability(Ability::emerge("{5}{C}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::permanent().up_to(Amount::Fixed(2))],
                tap_and_stun(Objects::EachTarget),
            )
            .with_text("When you cast this spell, tap up to two target permanents. Put a stun counter on each of them."),
        )
        .with_keywords(&[Keyword::Flying])
}
