use crate::helpers::*;
use crate::ids::HERE_COMES_A_NEW_HERO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Here Comes a New Hero!: Target player draws X cards. Create a token that's a copy of up to one target creature with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HERE_COMES_A_NEW_HERO, "Here Comes a New Hero!", "{X}{2}{U}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::object(ObjectFilter::creature().max_mana_value_amount(Amount::X))
                .optional(),
        ],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::X,
            },
            token_copy(Objects::Target(1), Default::default()),
        ]),
    )
}
