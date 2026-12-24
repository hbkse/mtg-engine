use crate::helpers::*;
use crate::ids::WINTERMOOR_COMMANDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wintermoor Commander: Deathtouch
// Wintermoor Commander's toughness is equal to the number of Knights you control.
// Whenever this creature attacks, another target Knight you control gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    let knights = || ObjectFilter::permanent().subtype("Knight").you_control();
    CardDefinition::creature(
        WINTERMOOR_COMMANDER,
        "Wintermoor Commander",
        "{W}{B}",
        &["Human", "Knight"],
        2,
        0,
    )
    .star_pt(false, true)
    .with_keywords(&[Keyword::Deathtouch])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Fixed(2),
            toughness: count(knights()),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(knights().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("Whenever this creature attacks, another target Knight you control gains indestructible until end of turn."),
    )
}
