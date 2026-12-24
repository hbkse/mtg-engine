use crate::helpers::*;
use crate::ids::DARING_FIENDBONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Daring Fiendbonder: Haste
// This creature attacks each combat if able.
// {1}{B}, Exile this card from your graveyard: Put an indestructible counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARING_FIENDBONDER, "Daring Fiendbonder", "{3}{B}", &["Human", "Warlock"], 5, 1)
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            from_graveyard(
                vec![mana("{1}{B}"), Cost::ExileThis],
                vec![TargetSpec::creature()],
                // Rule 122.1b: a keyword counter.
                put_counters(Objects::Target(0), named("indestructible"), 1),
                true,
            )
            .with_text("{1}{B}, Exile this card from your graveyard: Put an indestructible counter on target creature. Activate only as a sorcery."),
        )
}
