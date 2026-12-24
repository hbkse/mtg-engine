use crate::helpers::*;
use crate::ids::SLAYERS_STRONGHOLD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Slayers' Stronghold: {T}: Add {C}.
// {R}{W}, {T}: Target creature gets +2/+0 and gains vigilance and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(SLAYERS_STRONGHOLD, "Slayers' Stronghold")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{R}{W}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    pump_and_grant(0, 2, 0, Keyword::Vigilance),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("{R}{W}, {T}: Target creature gets +2/+0 and gains vigilance and haste until end of turn."),
        )
}
