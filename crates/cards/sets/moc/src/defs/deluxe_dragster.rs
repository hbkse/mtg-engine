use crate::ids::DELUXE_DRAGSTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Deluxe Dragster: This Vehicle can't be blocked except by Vehicles.
// Whenever this Vehicle deals combat damage to a player, you may cast target instant or sorcery card from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DELUXE_DRAGSTER, "Deluxe Dragster", "{4}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().not_subtype("Vehicle"),
            ),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .owned_by(ControllerFilter::TriggeringPlayer),
                )],
                Effect::cast_any_number(Objects::Target(0), true).exiled_instead_of_graveyard(),
            )
            .with_text("Whenever this Vehicle deals combat damage to a player, you may cast target instant or sorcery card from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead."),
        )
        .with_ability(Ability::crew(2))
}
