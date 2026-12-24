use crate::helpers::*;
use crate::ids::TOCASIA_DIG_SITE_MENTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::Together;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tocasia, Dig Site Mentor: Creatures you control have vigilance and "{T}: Surveil 1." (To surveil 1, look at the top card of your library. You may put that card into your graveyard.)
// {2}{G}{G}{W}{W}{U}{U}, Exile this card from your graveyard: Return any number of target artifact cards with total mana value 10 or less from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOCASIA_DIG_SITE_MENTOR,
        "Tocasia, Dig Site Mentor",
        "{1}{G}{W}{U}",
        &["Human", "Artificer"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Vigilance))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(
            Ability::activated(vec![Cost::Tap], vec![], Effect::surveil(1))
                .with_text("{T}: Surveil 1."),
        ),
    }))
    .with_ability(
        from_graveyard(
            vec![mana("{2}{G}{G}{W}{W}{U}{U}"), Cost::ExileThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )
            .any_number()
            .together(Together::TotalManaValueAtMost(Amount::Fixed(10)))],
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            true,
        )
        .with_text("{2}{G}{G}{W}{W}{U}{U}, Exile this card from your graveyard: Return any number of target artifact cards with total mana value 10 or less from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
