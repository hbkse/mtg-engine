use crate::helpers::*;
use crate::ids::OSGIR_THE_RECONSTRUCTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
// Osgir, the Reconstructor: Vigilance
// {1}, Sacrifice an artifact: Target creature you control gets +2/+0 until end of turn.
// {X}, {T}, Exile an artifact card with mana value X from your graveyard: Create two tokens that are copies of the exiled card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OSGIR_THE_RECONSTRUCTOR, "Osgir, the Reconstructor", "{2}{R}{W}", &["Giant", "Artificer"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                ],
                vec![TargetSpec::creature().you_control()],
                Effect::pump(0, 2, 0),
            )
            .with_text("{1}, Sacrifice an artifact: Target creature you control gets +2/+0 until end of turn."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{X}"),
                    Cost::Tap,
                    Cost::ExileMatching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Artifact)
                            .you_own()
                            .mana_value_amount(Amount::X),
                    ),
                ],
                vec![],
                Effect::CreateTokenCopies {
                    tapped: false,
                    of: Objects::PaidForCost,
                    count: Amount::Fixed(2),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    attached_to: None,
                },
            )
            .with_text("{X}, {T}, Exile an artifact card with mana value X from your graveyard: Create two tokens that are copies of the exiled card. Activate only as a sorcery."),
        )
}
