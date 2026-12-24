use crate::ids::TRANSFORMING_FLOURISH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Transforming Flourish: Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)
// Destroy target artifact or creature you don't control. If that permanent is destroyed this way, its controller exiles cards from the top of their library until they exile a nonland card, then they may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    let nonland_in_exile = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    // Rule 608.2h: whoever last controlled the destroyed permanent.
    let its_controller = PlayerRef::ControllerOfTarget(0);
    CardDefinition::instant(TRANSFORMING_FLOURISH, "Transforming Flourish", "{2}{R}")
        .with_ability(Ability::demonstrate())
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Creature])
                    .controlled_by(ControllerFilter::Opponent),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)).named("destroyed"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("destroyed"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::ExileFromTopUntil {
                            player: its_controller,
                            until: ExileUntil::Matching(nonland_in_exile()),
                            with_source: false,
                        }
                        .named("exiled"),
                        Effect::may_cast(
                            Objects::Matching(nonland_in_exile().among(Objects::named("exiled"))),
                            true,
                        )
                        .cast_by(its_controller),
                    ]),
                ),
            ]),
        )
}
