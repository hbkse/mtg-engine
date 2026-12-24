use crate::ids::MIND_INTO_MATTER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Mind into Matter: Draw X cards. Then you may put a permanent card with mana value X or less from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_INTO_MATTER, "Mind into Matter", "{X}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&CardType::PERMANENT_TYPES)
                    .max_mana_value_amount(Amount::X),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
