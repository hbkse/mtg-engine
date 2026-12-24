use crate::ids::PETRIFIED_HAMLET;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Petrified Hamlet: When this land enters, choose a land card name.
// Activated abilities of sources with the chosen name can't be activated unless they're mana abilities.
// Lands with the chosen name have "{T}: Add {C}."
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(PETRIFIED_HAMLET, "Petrified Hamlet")
        .with_ability(
            Ability::when_enters(Effect::ChooseCardName(EnterChoiceKind::LandCardName))
                .with_text("When this land enters, choose a land card name."),
        )
        .with_ability(Ability::Static(
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any).chosen_name())
                .except_mana_abilities(),
        ))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().with_type(Land).chosen_name(),
            ability: Box::new(Ability::tap_for_mana(Colorless)),
        }))
        .with_ability(Ability::tap_for_mana(Colorless))
}
