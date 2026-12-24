use crate::ids::LASHWEED_LURKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lashweed Lurker: Emerge {5}{G}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, you may put target nonland permanent on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LASHWEED_LURKER, "Lashweed Lurker", "{8}", &["Eldrazi", "Horror"], 5, 4)
    .with_ability(Ability::emerge("{5}{G}{U}"))
    .with_ability(
        Ability::triggered(Trigger::you_cast_this_spell(), vec![TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))], Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                }),
            })
            .with_text("When you cast this spell, you may put target nonland permanent on top of its owner's library."),
    )
}
