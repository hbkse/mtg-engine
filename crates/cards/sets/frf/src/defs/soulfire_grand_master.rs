use crate::helpers::*;
use crate::ids::SOULFIRE_GRAND_MASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Soulfire Grand Master: Lifelink
// Instant and sorcery spells you control have lifelink.
// {2}{U/R}{U/R}: The next time you cast an instant or sorcery spell from your hand this turn, put that card into your hand instead of into your graveyard as it resolves.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOULFIRE_GRAND_MASTER, "Soulfire Grand Master", "{1}{W}", &["Human", "Monk"], 2, 2)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(Ability::grant(
            instant_or_sorcery_spell().you_control(),
            Keyword::Lifelink,
        ))
        // Rules 611.2f, 608.2n, 614.1a.
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U/R}{U/R}")],
                vec![],
                Effect::NextSpellThisTurn {
                    spells: instant_or_sorcery_spell().cast_from_hand(),
                    ability: Box::new(Ability::Static(StaticAbility::ToHandAsItResolves)),
                },
            )
            .with_text("{2}{U/R}{U/R}: The next time you cast an instant or sorcery spell from your hand this turn, put that card into your hand instead of into your graveyard as it resolves."),
        )
}
