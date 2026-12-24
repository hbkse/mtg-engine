use crate::ids::TRAVELERS_CLOAK;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Traveler's Cloak: Enchant creature
// As this Aura enters, choose a land type.
// When this Aura enters, draw a card.
// Enchanted creature has landwalk of the chosen type. (It can't be blocked as long as defending player controls a land of that type.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TRAVELERS_CLOAK,
        "Traveler's Cloak",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::LandType))
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        // Rule 607.2d: the type chosen for this Aura.
        ability: Box::new(Ability::landwalk(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .chosen_type(),
        )),
    }))
}
