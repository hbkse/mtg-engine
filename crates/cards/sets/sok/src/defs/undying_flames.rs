use crate::ids::UNDYING_FLAMES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Undying Flames: Exile cards from the top of your library until you exile a nonland card. Undying Flames deals damage to any target equal to that card's mana value.
// Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps, copy this spell except for its epic ability. You may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNDYING_FLAMES, "Undying Flames", "{4}{R}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(
                        ObjectFilter::card_in_exile().not_type(CardType::Land),
                    ),
                    with_source: false,
                }
                .named("exiled"),
                // "That card's mana value": the lands exiled with it have
                // none (rule 202.3a).
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .not_type(CardType::Land)
                                .among(Objects::named("exiled")),
                        ),
                        what: Aggregate::TotalManaValue,
                    },
                },
            ]),
        )
        .with_keywords(&[Keyword::Epic])
}
