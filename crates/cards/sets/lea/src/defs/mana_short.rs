use crate::ids::MANA_SHORT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mana Short: Tap all lands target player controls and that player loses all unspent mana.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MANA_SHORT, "Mana Short", "{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Tap(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by_target(0),
            )),
            // Rule 106.4.
            Effect::LoseUnspentMana(PlayerRef::Target(0)),
        ]),
    )
}
