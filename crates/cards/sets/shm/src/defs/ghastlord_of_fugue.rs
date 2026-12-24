use crate::ids::GHASTLORD_OF_FUGUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ghastlord of Fugue: This creature can't be blocked.
// Whenever this creature deals combat damage to a player, that player reveals their hand. You choose a card from it. That player exiles that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHASTLORD_OF_FUGUE,
        "Ghastlord of Fugue",
        "{U/B}{U/B}{U/B}{U/B}{U/B}",
        &["Spirit", "Avatar"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::Matching(
                    ObjectFilter::card_in_hand().triggering_player_controls(),
                )),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Triggering),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player reveals their hand. You choose a card from it. That player exiles that card."),
    )
}
