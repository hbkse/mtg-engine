use crate::helpers::*;
use crate::ids::SCION_OF_DARKNESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scion of Darkness: Trample
// Whenever this creature deals combat damage to a player, you may put target creature card from that player's graveyard onto the battlefield under your control.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_DARKNESS,
        "Scion of Darkness",
        "{5}{B}{B}{B}",
        &["Avatar"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::TriggeringPlayer),
            )],
            may(Effect::put_onto_battlefield(Objects::Target(0))),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may put target creature card from that player's graveyard onto the battlefield under your control."),
    )
    .with_ability(Ability::cycling("{3}"))
}
