use crate::ids::CONSECRATE_CONSUME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Consecrate // Consume
// Consecrate ({1}{W/B}, Instant): Exile target card from a graveyard. Draw a card.
// Consume ({2}{W}{B}, Sorcery): Target player sacrifices a creature with the greatest power among creatures they control. You gain life equal to its power.
pub fn card() -> CardDefinition {
    let id = CONSECRATE_CONSUME;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Consecrate", "{1}{W/B}").spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
        ),
        CardDefinition::sorcery(id, "Consume", "{2}{W}{B}").spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                    count: Amount::Fixed(1),
                }
                .named("sacrificed"),
                // Its power as it last existed; a negative power gains nothing.
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::at_least_zero(Amount::Quantity {
                        of: Objects::named("sacrificed"),
                        what: Quantity::Power,
                    }),
                },
            ]),
        ),
    )
}
