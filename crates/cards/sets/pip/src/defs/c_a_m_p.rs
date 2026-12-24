use crate::helpers::*;
use crate::ids::C_A_M_P;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// C.A.M.P.: Whenever fortified land is tapped for mana, put a +1/+1 counter on target creature you control. If that creature shares a color with the mana that land produced, create a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
// Fortify {3} ({3}: Attach to target land you control. Fortify only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(C_A_M_P, "C.A.M.P.", "{3}")
        .with_subtypes(&["Fortification"])
        .with_ability(
            Ability::triggered(
                Trigger::TappedForMana(ObjectFilter::attached()),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    plus_counter(0),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature().sharing_color_with_mana_produced(),
                        },
                        Effect::create_tokens(token("pip", token_ids::JUNK), 1),
                    ),
                ]),
            )
            .with_text("Whenever fortified land is tapped for mana, put a +1/+1 counter on target creature you control. If that creature shares a color with the mana that land produced, create a Junk token. (It's an artifact with \"{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.\")"),
        )
        .with_ability(Ability::fortify("{3}"))
}
