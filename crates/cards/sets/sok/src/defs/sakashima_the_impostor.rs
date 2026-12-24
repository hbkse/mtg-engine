use crate::helpers::*;
use crate::ids::SAKASHIMA_THE_IMPOSTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Sakashima the Impostor: You may have Sakashima the Impostor enter as a copy of any creature on the battlefield, except its name is Sakashima the Impostor, it's legendary in addition to its other types, and it has "{2}{U}{U}: Return Sakashima the Impostor to its owner's hand at the beginning of the next end step."
pub fn card() -> CardDefinition {
    let returns = Ability::activated(vec![mana("{2}{U}{U}")], vec![],
    // Rule 400.7: only while it's the same object.
    at_next_end_step(Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self()))))
    .with_text("{2}{U}{U}: Return Sakashima the Impostor to its owner's hand at the beginning of the next end step.");
    CardDefinition::creature(
        SAKASHIMA_THE_IMPOSTOR,
        "Sakashima the Impostor",
        "{2}{U}{U}",
        &["Human", "Rogue"],
        3,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            name: Some("Sakashima the Impostor".into()),
            add_supertypes: vec![Supertype::Legendary],
            add_abilities: vec![returns],
            ..Default::default()
        },
        then: None,
    }))
}
