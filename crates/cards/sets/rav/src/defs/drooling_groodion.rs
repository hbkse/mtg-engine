use crate::helpers::*;
use crate::ids::DROOLING_GROODION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drooling Groodion: {2}{B}{G}, Sacrifice a creature: Target creature gets +2/+2 until end of turn. Another target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROOLING_GROODION, "Drooling Groodion", "{3}{B}{B}{G}", &["Beast"], 4, 3)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{B}{G}"),
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![TargetSpec::creature(), TargetSpec::creature()],
                Effect::seq(vec![Effect::pump(0, 2, 2), Effect::pump(1, -2, -2)]),
            )
            .with_text("{2}{B}{G}, Sacrifice a creature: Target creature gets +2/+2 until end of turn. Another target creature gets -2/-2 until end of turn."),
        )
}
