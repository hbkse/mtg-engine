use crate::ids::BORBORYGMOS_ENRAGED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Borborygmos Enraged: Trample
// Whenever Borborygmos Enraged deals combat damage to a player, reveal the top three cards of your library. Put all land cards revealed this way into your hand and the rest into your graveyard.
// Discard a land card: Borborygmos Enraged deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORBORYGMOS_ENRAGED,
        "Borborygmos Enraged",
        "{4}{R}{R}{G}{G}",
        &["Cyclops"],
        7,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(3)),
                }),
                // "All land cards": every match is taken.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever Borborygmos Enraged deals combat damage to a player, reveal the top three cards of your library. Put all land cards revealed this way into your hand and the rest into your graveyard."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Land),
            )],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("Discard a land card: Borborygmos Enraged deals 3 damage to any target."),
    )
}
