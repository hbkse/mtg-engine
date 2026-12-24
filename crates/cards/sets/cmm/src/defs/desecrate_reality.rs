use crate::helpers::*;
use crate::ids::DESECRATE_REALITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Desecrate Reality: For each opponent, exile up to one target permanent that player controls with an even mana value. (Zero is even.)
// Adamant — If at least three colorless mana was spent to cast this spell, return a permanent card with an odd mana value from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESECRATE_REALITY, "Desecrate Reality", "{7}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::permanent()
                    .opponent_controls()
                    .even_mana_value(),
            )
            .one_per_controller(),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget),
            Effect::when(
                adamant(ManaType::Colorless),
                // Rule 608.2d: no target; chosen as it resolves.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: permanent_card(FilterZone::Graveyard)
                        .with(Predicate::ManaValueParity(1)),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ]),
    )
}
