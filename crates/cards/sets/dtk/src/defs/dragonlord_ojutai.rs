use crate::helpers::*;
use crate::ids::DRAGONLORD_OJUTAI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragonlord Ojutai: Flying
// Dragonlord Ojutai has hexproof as long as it's untapped.
// Whenever Dragonlord Ojutai deals combat damage to a player, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGONLORD_OJUTAI, "Dragonlord Ojutai", "{3}{W}{U}", &["Elder", "Dragon"], 5, 4)
    .legendary().with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        Condition::Matches { what: Objects::This, filter: ObjectFilter::creature().tapped(false) },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("Whenever Dragonlord Ojutai deals combat damage to a player, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."),
    )
}
