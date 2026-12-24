use crate::ids::THADA_ADEL_ACQUISITOR;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Thada Adel, Acquisitor: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Whenever Thada Adel deals combat damage to a player, search that player's library for an artifact card and exile it. Then that player shuffles. Until end of turn, you may play that card.
pub fn card() -> CardDefinition {
    let that_player = PlayerRef::Triggering;
    CardDefinition::creature(
        THADA_ADEL_ACQUISITOR,
        "Thada Adel, Acquisitor",
        "{1}{U}{U}",
        &["Merfolk", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::LibraryOf(that_player),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                }
                .named("taken"),
                Effect::GrantPlayerAbilities {
                    about: None,
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::MayPlay {
                        filter: ObjectFilter::in_zone(FilterZone::Exile)
                            .among(Objects::named("taken")),
                        cast_only: false,
                        free: false,
                        once_per_type: false,
                        condition: None,
                        additional_costs: vec![],
                        life_for_mana_value: false,
                        exiled_instead_of_graveyard: false,
                    })],
                },
            ]),
        )
        .with_text("Whenever Thada Adel deals combat damage to a player, search that player's library for an artifact card and exile it. Then that player shuffles. Until end of turn, you may play that card."),
    )
}
