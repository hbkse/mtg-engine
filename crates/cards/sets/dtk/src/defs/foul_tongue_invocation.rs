use crate::helpers::*;
use crate::ids::FOUL_TONGUE_INVOCATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Foul-Tongue Invocation: As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
// Target player sacrifices a creature of their choice. If you revealed a Dragon card or controlled a Dragon as you cast this spell, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOUL_TONGUE_INVOCATION, "Foul-Tongue Invocation", "{2}{B}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::RevealFromHand(
            ObjectFilter::in_zone(FilterZone::Hand).subtype("Dragon"),
        )))
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::Any(vec![
                        Condition::AdditionalCostPaid,
                        Condition::WhenCast(Box::new(you_control_one(
                            ObjectFilter::permanent().subtype("Dragon"),
                        ))),
                    ]),
                    Effect::gain_life(4),
                ),
            ]),
        )
}
