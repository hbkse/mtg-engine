use crate::helpers::*;
use crate::ids::REPUDIATE_REPLICATE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Repudiate // Replicate
// Repudiate ({G/U}{G/U}, Instant): Counter target activated or triggered ability. (Mana abilities can't be targeted.)
// Replicate ({1}{G}{U}, Sorcery): Create a token that's a copy of target creature you control.
pub fn card() -> CardDefinition {
    let id = REPUDIATE_REPLICATE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Repudiate", "{G/U}{G/U}")
            .spell(vec![TargetSpec::stack_ability()], Effect::counter(0)),
        CardDefinition::sorcery(id, "Replicate", "{1}{G}{U}").spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
        ),
    )
}
