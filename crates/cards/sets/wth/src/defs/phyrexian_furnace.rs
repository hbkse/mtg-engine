use crate::helpers::*;
use crate::ids::PHYREXIAN_FURNACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Phyrexian Furnace: {T}: Exile the bottom card of target player's graveyard.
// {1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_FURNACE, "Phyrexian Furnace", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::TargetPlayer(0))
                        .bottom_of_graveyard_among(ObjectFilter::card_in_graveyard()),
                )),
            )
            .with_text("{T}: Exile the bottom card of target player's graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
            )
            .with_text(
                "{1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a card.",
            ),
        )
}
