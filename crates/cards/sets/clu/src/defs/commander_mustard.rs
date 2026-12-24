use crate::helpers::*;
use crate::ids::COMMANDER_MUSTARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Commander Mustard: Vigilance
// Other Soldiers you control have vigilance, trample, and haste.
// {2}{R}{W}: Until end of turn, Soldiers you control gain "Whenever this creature attacks, it deals 1 damage to defending player."
pub fn card() -> CardDefinition {
    let other_soldiers = || {
        ObjectFilter::permanent()
            .subtype("Soldier")
            .you_control()
            .other()
    };
    CardDefinition::creature(COMMANDER_MUSTARD, "Commander Mustard", "{3}{R}{W}", &["Human", "Soldier"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::grant(other_soldiers(), Keyword::Vigilance))
        .with_ability(Ability::grant(other_soldiers(), Keyword::Trample))
        .with_ability(Ability::grant(other_soldiers(), Keyword::Haste))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}{W}")],
                vec![],
                // Rule 611.2c: only the Soldiers you control as it resolves.
                Effect::gain_ability(
                    Objects::Matching(ObjectFilter::permanent().subtype("Soldier").you_control()),
                    Ability::when_attacks(Effect::damage(
                        1,
                        DamageTo::Players(PlayerRef::DefendingPlayer),
                    ))
                    .with_text("Whenever this creature attacks, it deals 1 damage to defending player."),
                ),
            )
            .with_text("{2}{R}{W}: Until end of turn, Soldiers you control gain \"Whenever this creature attacks, it deals 1 damage to defending player.\""),
        )
}
