use crate::helpers::*;
use crate::ids::KITSA_OTTERBALL_ELITE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kitsa, Otterball Elite: Vigilance
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// {T}: Draw a card, then discard a card.
// {2}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy. Activate only if Kitsa's power is 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITSA_OTTERBALL_ELITE,
        "Kitsa, Otterball Elite",
        "{1}{U}",
        &["Otter", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], loot())
            .with_text("{T}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().min_power(3),
            }),
            ..ActivatedAbility::new(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
                // Rule 707.10c: the copy's controller may choose new targets.
                Effect::copy_spell(0),
            )
        })
        .with_text("{2}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy. Activate only if Kitsa's power is 3 or greater."),
    )
}
