use crate::helpers::*;
use crate::ids::LANDROVAL_HORIZON_WITNESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Landroval, Horizon Witness: Flying
// Whenever two or more creatures you control attack a player, target attacking creature without flying gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LANDROVAL_HORIZON_WITNESS, "Landroval, Horizon Witness", "{4}{W}", &["Bird", "Noble"], 3, 4)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(
                Who::You,
                ObjectFilter::creature().attacking_player(ControllerFilter::Opponent),
                2,
            ),
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().without_keyword(Keyword::Flying),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever two or more creatures you control attack a player, target attacking creature without flying gains flying until end of turn."),
    )
}
