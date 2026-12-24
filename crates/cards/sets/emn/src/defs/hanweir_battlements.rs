use crate::helpers::*;
use crate::ids::{HANWEIR_BATTLEMENTS, HANWEIR_GARRISON, HANWEIR_THE_WRITHING_TOWNSHIP};
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hanweir Battlements: {T}: Add {C}.
// {R}, {T}: Target creature gains haste until end of turn.
// {3}{R}{R}, {T}: If you both own and control this land and a creature named Hanweir Garrison, exile them, then meld them into Hanweir, the Writhing Township.
pub fn card() -> CardDefinition {
    let garrison = || ObjectFilter::creature().named("Hanweir Garrison");
    CardDefinition::land(HANWEIR_BATTLEMENTS, "Hanweir Battlements")
        .melds_with(HANWEIR_GARRISON, HANWEIR_THE_WRITHING_TOWNSHIP)
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::add_mana(ManaType::Colorless),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(mtg_engine_core::effect::Objects::Target(0), Keyword::Haste),
            )
            .with_text("{R}, {T}: Target creature gains haste until end of turn."),
        )
        .with_ability(
            // Rules 701.42a / 713.1a.
            Ability::activated(
                vec![mana("{3}{R}{R}"), Cost::Tap],
                vec![],
                Effect::when(
                    you_own_and_control_this_and(garrison()),
                    Effect::meld_with(garrison().you_own().you_control()),
                ),
            )
            .with_text("{3}{R}{R}, {T}: If you both own and control this land and a creature named Hanweir Garrison, exile them, then meld them into Hanweir, the Writhing Township."),
        )
}
