use crate::ids::GWENOM_REMORSELESS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gwenom, Remorseless: Deathtouch, lifelink
// Whenever Gwenom attacks, until end of turn, you may look at the top card of your library any time and you may play cards from the top of your library. If you cast a spell this way, pay life equal to its mana value rather than pay its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GWENOM_REMORSELESS,
        "Gwenom, Remorseless",
        "{3}{B}{B}",
        &["Symbiote", "Spider", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(
        Ability::when_attacks(Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::MayLookAtTopOfLibrary),
                // Rules 601.3 / 118.9b.
                Ability::Static(StaticAbility::MayPlay {
                    exiled_instead_of_graveyard: false,
                    filter: ObjectFilter::card_in_library()
                        .you_control()
                        .top_of_library(),
                    cast_only: false,
                    free: false,
                    once_per_type: false,
                    condition: None,
                    additional_costs: vec![],
                    life_for_mana_value: true,
                }),
            ]))
        .with_text("Whenever Gwenom attacks, until end of turn, you may look at the top card of your library any time and you may play cards from the top of your library. If you cast a spell this way, pay life equal to its mana value rather than pay its mana cost."),
    )
}
