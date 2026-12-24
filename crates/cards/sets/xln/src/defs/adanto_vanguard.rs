use crate::helpers::*;
use crate::ids::ADANTO_VANGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Adanto Vanguard: As long as this creature is attacking, it gets +2/+0.
// Pay 4 life: This creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADANTO_VANGUARD,
        "Adanto Vanguard",
        "{1}{W}",
        &["Vampire", "Soldier"],
        1,
        1,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().attacking(),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(4)],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("Pay 4 life: This creature gains indestructible until end of turn."),
    )
}
