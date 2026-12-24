use crate::helpers::*;
use crate::ids::ALCHEMISTS_REFUGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Alchemist's Refuge: {T}: Add {C}.
// {G}{U}, {T}: You may cast spells this turn as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::land(ALCHEMISTS_REFUGE, "Alchemist's Refuge")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{G}{U}"), Cost::Tap],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(
                    StaticAbility::CastAsThoughFlash {
                        spells: ObjectFilter::spell(),
                    },
                )]),
            )
            .with_text("{G}{U}, {T}: You may cast spells this turn as though they had flash."),
        )
}
