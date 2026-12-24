use crate::helpers::*;
use crate::ids::KESSIG_WOLF_RUN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Kessig Wolf Run: {T}: Add {C}.
// {X}{R}{G}, {T}: Target creature gets +X/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(KESSIG_WOLF_RUN, "Kessig Wolf Run")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{X}{R}{G}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::X,
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            )
            .with_text(
                "{X}{R}{G}, {T}: Target creature gets +X/+0 and gains trample until end of turn.",
            ),
        )
}
