use crate::helpers::*;
use crate::ids::MANASCAPE_REFRACTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Manascape Refractor: This artifact enters tapped.
// This artifact has all activated abilities of all lands on the battlefield.
// You may spend mana as though it were mana of any color to pay the activation costs of this artifact's abilities.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANASCAPE_REFRACTOR, "Manascape Refractor", "{3}")
        .with_ability(Ability::enters_tapped())
        // Rule 613.1f: an ability-adding effect; the intrinsic mana abilities
        // of basic land types (305.6) are among them (ruling).
        .with_ability(Ability::Static(StaticAbility::has_abilities_of(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .for_any_player(),
            false,
        )))
        // Rule 609.4b.
        .with_ability(Ability::Static(StaticAbility::SpendAsThoughAnyColor {
            any_type: false,
            mana: None,
            abilities_of: ObjectFilter::attached_self(),
        }))
}
