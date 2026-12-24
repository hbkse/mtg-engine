use crate::helpers::*;
use crate::ids::BOLASS_CITADEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bolas's Citadel: You may look at the top card of your library any time.
// You may play lands and cast spells from the top of your library. If you cast a spell this way, pay life equal to its mana value rather than pay its mana cost.
// {T}, Sacrifice ten nonland permanents: Each opponent loses 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOLASS_CITADEL, "Bolas's Citadel", "{3}{B}{B}{B}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: true,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::sacrifice_permanents(
                        ObjectFilter::permanent()
                            .not_type(CardType::Land)
                            .you_control(),
                        10,
                        vec![],
                    ),
                ],
                vec![],
                lose(10, PlayerRef::EachOpponent),
            )
            .with_text("{T}, Sacrifice ten nonland permanents: Each opponent loses 10 life."),
        )
}
