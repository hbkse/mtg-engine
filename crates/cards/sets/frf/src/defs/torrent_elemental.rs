use crate::helpers::*;
use crate::ids::TORRENT_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Torrent Elemental: Flying
// Whenever this creature attacks, tap all creatures defending player controls.
// {3}{B/G}{B/G}: Put this card from exile onto the battlefield tapped. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TORRENT_ELEMENTAL, "Torrent Elemental", "{4}{U}", &["Elemental"], 3, 5)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(Effect::Tap(Objects::Matching(opponents_creatures())))
            .with_text("Whenever this creature attacks, tap all creatures defending player controls."),
    )
    .with_ability(
        Ability::Activated(
            ActivatedAbility {
                sorcery_speed: true,
                ..ActivatedAbility::new(
                    vec![mana("{3}{B/G}{B/G}")],
                    vec![],
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                )
                .in_exile()
            },
        )
        .with_text("{3}{B/G}{B/G}: Put this card from exile onto the battlefield tapped. Activate only as a sorcery."),
    )
}
