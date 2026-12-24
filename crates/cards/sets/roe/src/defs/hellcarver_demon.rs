use crate::ids::HELLCARVER_DEMON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hellcarver Demon: Flying
// Whenever this creature deals combat damage to a player, sacrifice all other permanents you control and discard your hand. Exile the top six cards of your library. You may cast any number of spells from among cards exiled this way without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HELLCARVER_DEMON, "Hellcarver Demon", "{3}{B}{B}{B}", &["Demon"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::Matching(ObjectFilter::permanent().you_control().other())),
                    Effect::DiscardObjects(Objects::Matching(ObjectFilter::card_in_hand().you_own())),
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(6)),
                    }).named("exiled"),
                    // Rule 608.2g: cast while this resolves.
                    Effect::CastAnyNumber {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .among(Objects::named("exiled"))
                                .not_type(CardType::Land),
                        ),
                        free: true,
                        play_lands: false,
                        spells: None,
                        max_total_mana_value: None,
                        exiled_instead_of_graveyard: false,
                        max: None,
                    },
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, sacrifice all other permanents you control and discard your hand. Exile the top six cards of your library. You may cast any number of spells from among cards exiled this way without paying their mana costs."),
        )
}
