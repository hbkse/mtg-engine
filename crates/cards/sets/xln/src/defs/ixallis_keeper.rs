use crate::helpers::*;
use crate::ids::IXALLIS_KEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ixalli's Keeper: {7}{G}, {T}, Sacrifice this creature: Target creature gets +5/+5 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IXALLIS_KEEPER,
        "Ixalli's Keeper",
        "{1}{G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{7}{G}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 5, 5),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text("{7}{G}, {T}, Sacrifice this creature: Target creature gets +5/+5 and gains trample until end of turn."),
    )
}
