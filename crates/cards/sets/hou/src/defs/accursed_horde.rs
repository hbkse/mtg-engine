use crate::helpers::*;
use crate::ids::ACCURSED_HORDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Accursed Horde: {1}{B}: Target attacking Zombie gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACCURSED_HORDE,
        "Accursed Horde",
        "{3}{B}",
        &["Zombie"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Zombie").attacking(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("{1}{B}: Target attacking Zombie gains indestructible until end of turn."),
    )
}
