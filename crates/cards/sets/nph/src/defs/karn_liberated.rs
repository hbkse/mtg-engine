use crate::ids::KARN_LIBERATED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karn Liberated: +4: Target player exiles a card from their hand.
// −3: Exile target permanent.
// −14: Restart the game, leaving in exile all non-Aura permanent cards exiled with Karn. Then put those cards onto the battlefield under your control.
pub fn card() -> CardDefinition {
    use CardType::*;
    CardDefinition::planeswalker(KARN_LIBERATED, "Karn Liberated", "{7}", "Karn", 6)
        .legendary()
        // Rule 607.2a: the first two abilities exile cards "with Karn",
        // the third's linked cards (rulings).
        .with_ability(
            Ability::loyalty(
                4,
                vec![TargetSpec::player()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::ExileWithSource,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("+4: Target player exiles a card from their hand."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![TargetSpec::permanent()],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("−3: Exile target permanent."),
        )
        // Rule 728: restarting the game; the rest of the effect is followed
        // just before the new game's first turn (728.4).
        .with_ability(
            Ability::loyalty(
                -14,
                vec![],
                Effect::restart_game(
                    ObjectFilter::card_in_exile()
                        .exiled_with_source()
                        .any_type(&[Artifact, Creature, Enchantment, Land, Planeswalker, Battle])
                        .not_subtype("Aura"),
                    Effect::put_onto_battlefield(Objects::named("kept")),
                ),
            )
            .with_text("−14: Restart the game, leaving in exile all non-Aura permanent cards exiled with Karn. Then put those cards onto the battlefield under your control."),
        )
}
