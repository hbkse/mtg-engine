use crate::helpers::*;
use crate::ids::DEPOSE_DEPLOY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Depose // Deploy
// Depose ({1}{W/U}, Instant): Tap target creature. Draw a card.
// Deploy ({2}{W}{U}, Instant): Create two 1/1 colorless Thopter artifact creature tokens with flying, then you gain 1 life for each creature you control.
pub fn card() -> CardDefinition {
    let id = DEPOSE_DEPLOY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Depose", "{1}{W/U}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::draw(1)]),
        ),
        CardDefinition::instant(id, "Deploy", "{2}{W}{U}").spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("rna", token_ids::THOPTER_1_1_COLORLESS), 2),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(creatures_you_control()),
                },
            ]),
        ),
    )
}
