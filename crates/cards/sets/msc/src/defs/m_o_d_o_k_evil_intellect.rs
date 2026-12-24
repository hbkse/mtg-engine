use crate::ids::M_O_D_O_K_EVIL_INTELLECT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// M.O.D.O.K., Evil Intellect: Flying
// Whenever you draw your second card each turn, target opponent sacrifices a nontoken creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        M_O_D_O_K_EVIL_INTELLECT,
        "M.O.D.O.K., Evil Intellect",
        "{3}{B}{B}",
        &["Villain"],
        3,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::opponent()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature().token(false),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you draw your second card each turn, target opponent sacrifices a nontoken creature of their choice."),
    )
}
