//! The mana that abilities could make (rule 106.7).

use super::{GameState, or_chosen_color};
use crate::ability::{Ability, StaticAbility};
use crate::effect::{Amount, Effect};
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaType;
use crate::object::GameObject;

impl GameState {
    /// Rule 106.7: every type of mana the permanent `id` could produce now:
    /// what its mana abilities would add if they resolved, ignoring whether
    /// their costs could be paid. An ability that itself depends on what
    /// other permanents could produce counts each permanent once, so two
    /// such abilities looking at each other produce nothing (106.5). A
    /// permanent that has left the battlefield is judged as it last existed
    /// there (608.2h).
    pub fn could_produce(&self, id: ObjectId) -> Vec<ManaType> {
        let _layers = self.layer_session();
        let mut out = vec![];
        self.could_produce_into(id, &mut vec![], &mut out);
        out.sort();
        out.dedup();
        out
    }

    pub(super) fn could_produce_into(
        &self,
        id: ObjectId,
        seen: &mut Vec<ObjectId>,
        out: &mut Vec<ManaType>,
    ) {
        if seen.contains(&id) {
            return;
        }
        seen.push(id);
        // Rule 608.2h: one that has left the battlefield, as it last existed
        // there ("the sacrificed land").
        let Some(obj) = self.last_known_object(id) else {
            return;
        };
        let there = self.object(id).is_some_and(|o| o.is_on_battlefield());
        let abilities = if there || !self.last_known.contains_key(&id) {
            self.abilities_of(id)
        } else {
            obj.card.abilities.to_vec()
        };
        for ability in abilities {
            if let Ability::Activated(a) = &ability
                && a.mana_ability
            {
                let tapped = a.costs.contains(&crate::ability::Cost::Tap);
                self.produced_by(&a.effect, obj, tapped, seen, out);
            }
        }
    }

    pub(super) fn produced_by(
        &self,
        effect: &Effect,
        obj: &GameObject,
        tapped: bool,
        seen: &mut Vec<ObjectId>,
        out: &mut Vec<ManaType>,
    ) {
        use crate::effect::ManaProduce;
        match effect {
            Effect::Sequence(effects) => {
                for e in effects {
                    self.produced_by(e, obj, tapped, seen, out);
                }
            }
            // Rule 106.7: what it would produce as it is now.
            Effect::If {
                condition,
                then,
                otherwise,
            } => {
                let holds = crate::engine::resolve::condition_holds(
                    self,
                    condition,
                    obj.controller,
                    Some(obj.id),
                    false,
                );
                if holds {
                    self.produced_by(then, obj, tapped, seen, out);
                } else if let Some(o) = otherwise {
                    self.produced_by(o, obj, tapped, seen, out);
                }
            }
            // Rule 106.7: whichever way the players answer.
            Effect::AnyPlayerMayPay {
                then, otherwise, ..
            } => {
                for e in then.iter().chain(otherwise) {
                    self.produced_by(e, obj, tapped, seen, out);
                }
            }
            Effect::ProduceMana { mana, .. } => {
                let mut types = vec![];
                self.types_produced(mana, obj, seen, &mut types);
                // Rule 106.7: taking into account the replacement effects
                // that apply (106.12b: as it's tapped for mana), in any
                // possible order.
                let kinds: Vec<Vec<ManaType>> = match mana {
                    ManaProduce::Fixed(kinds) => vec![kinds.clone()],
                    // One mana of each, all at once.
                    ManaProduce::EachColorAmong(_) => vec![types],
                    _ => {
                        // Zero mana has no type.
                        types
                            .into_iter()
                            .map(|t| vec![t; self.amount_produced(mana, t, obj)])
                            .collect()
                    }
                };
                for mana in kinds {
                    for replaced in crate::engine::replacement::possible_replaced_mana(
                        self,
                        obj.id,
                        obj.controller,
                        tapped,
                        mana,
                    ) {
                        out.extend(replaced);
                    }
                }
            }
            _ => {}
        }
    }

    /// How much mana `mana` adds for `obj`'s ability now (rule 608.2h), a
    /// number its cost settles counted as one (`Amount::once_paid_for`), when
    /// `kind` is the type chosen for it ("your devotion to that color");
    /// one for a kind that adds one mana of each type it names.
    pub(crate) fn amount_produced(
        &self,
        mana: &crate::effect::ManaProduce,
        kind: ManaType,
        obj: &GameObject,
    ) -> usize {
        use crate::effect::ManaProduce;
        let n = match mana {
            ManaProduce::Fixed(kinds) => return kinds.len(),
            ManaProduce::Choice { count, .. } => return *count as usize,
            ManaProduce::ChoiceCounted {
                count: Amount::DevotionToChosenColor,
                ..
            } => kind.color().map_or(0, |c| {
                self.evaluate_amount(&Amount::Devotion(vec![c]), obj.controller, Some(obj.id))
            }),
            ManaProduce::ChosenColor { count }
            | ManaProduce::ChoiceCounted { count, .. }
            | ManaProduce::CouldProduce { count, .. }
            | ManaProduce::AnyOfTypesProduced { count }
            | ManaProduce::AnyCombination { count, .. } => {
                self.evaluate_amount(&count.once_paid_for(), obj.controller, Some(obj.id))
            }
            ManaProduce::Per { filter, .. } => {
                targets::matching_objects(self, filter, Asker::new(obj.controller, Some(obj.id)))
                    .len() as i32
            }
            ManaProduce::NotedTypeAndAmount => return obj.noted_amount.len(),
            ManaProduce::DifferentColors { counts, .. } => {
                return counts.iter().sum::<u32>() as usize;
            }
            ManaProduce::NotedType
            | ManaProduce::CircledColors
            | ManaProduce::ChoiceOrChosenColor { .. }
            | ManaProduce::EachColorAmong(_)
            | ManaProduce::OneOfTypesProduced
            | ManaProduce::CommanderColorIdentity
            | ManaProduce::ManaCostOf(_)
            | ManaProduce::ColoredSymbolsOf(_)
            | ManaProduce::Symbols(_) => 1,
        };
        n.max(0) as usize
    }

    /// The types of mana `mana` adds for `obj`'s ability (see `produced_by`),
    /// before any replacement effect.
    pub(crate) fn types_produced(
        &self,
        mana: &crate::effect::ManaProduce,
        obj: &GameObject,
        seen: &mut Vec<ObjectId>,
        out: &mut Vec<ManaType>,
    ) {
        use crate::effect::ManaProduce;
        match mana {
            ManaProduce::Fixed(kinds) => out.extend(kinds.iter().copied()),
            ManaProduce::Choice { options, .. } | ManaProduce::ChoiceCounted { options, .. } => {
                out.extend(options.iter().copied())
            }
            ManaProduce::ChosenColor { .. } => {
                out.extend(obj.chosen_color.map(ManaType::from_color));
            }
            ManaProduce::ChoiceOrChosenColor { options } => {
                out.extend(or_chosen_color(options, obj.chosen_color));
            }
            ManaProduce::CircledColors => out.extend(self.circled_mana(obj.id)),
            ManaProduce::NotedType => out.extend(obj.noted_mana),
            ManaProduce::NotedTypeAndAmount => out.extend(obj.noted_amount.iter().copied()),
            ManaProduce::Per { mana, filter } => {
                if !targets::matching_objects(
                    self,
                    filter,
                    Asker::new(obj.controller, Some(obj.id)),
                )
                .is_empty()
                {
                    out.push(*mana);
                }
            }
            // Rule 106.1a: any of its colors (or named types).
            ManaProduce::AnyCombination {
                options, colors_of, ..
            } => out.extend(self.combination_types(
                options,
                colors_of.as_ref(),
                Asker::new(obj.controller, Some(obj.id)),
            )),
            ManaProduce::EachColorAmong(filter) => {
                for other in targets::matching_objects(
                    self,
                    filter,
                    Asker::new(obj.controller, Some(obj.id)),
                ) {
                    if let Some(c) = self.characteristics_arc(other) {
                        out.extend(c.colors.iter().map(|c| ManaType::from_color(*c)));
                    }
                }
            }
            // Only in triggered mana abilities (106.12a).
            ManaProduce::OneOfTypesProduced | ManaProduce::AnyOfTypesProduced { .. } => {}
            // Rule 903.4f: no commander, no mana.
            ManaProduce::CommanderColorIdentity => {}
            ManaProduce::DifferentColors { options, .. } => out.extend(options.iter().copied()),
            // Only in abilities that aren't mana abilities.
            ManaProduce::ManaCostOf(_)
            | ManaProduce::ColoredSymbolsOf(_)
            | ManaProduce::Symbols(_) => {}
            ManaProduce::CouldProduce {
                of, colors_only, ..
            } => {
                let mut found = vec![];
                // Rules 106.7 / 106.5: about what pays its cost ("the
                // sacrificed land"), it could produce nothing while no cost
                // is paid (`could_produce_by` is told what pays).
                let crate::effect::Objects::Matching(filter) = of else {
                    return;
                };
                for other in targets::matching_objects(
                    self,
                    filter,
                    Asker::new(obj.controller, Some(obj.id)),
                ) {
                    self.could_produce_into(other, seen, &mut found);
                }
                out.extend(
                    found
                        .into_iter()
                        .filter(|m| !colors_only || *m != ManaType::Colorless),
                );
            }
        }
    }

    /// The mana a player may choose among when activating the mana ability
    /// `index` of `source` (`ManaSource::mana_choice`): "Add {B} or {R}",
    /// "one mana of any color", or (rule 106.7) "one mana of any color that
    /// a land an opponent controls could produce"; or the types a
    /// replacement effect offers instead ("if you tap a land for mana, it
    /// produces one mana of a color of your choice instead", 106.12b).
    /// Empty when there is nothing to choose (or, for the last kind, nothing it could add,
    /// rule 106.5).
    pub fn mana_choices(&self, source: ObjectId, index: usize) -> Vec<ManaType> {
        let _layers = self.layer_session();
        match self.ability_list(source).get(index) {
            // What could pay its cost: any of it, until a payment names it.
            Some(Ability::Activated(a)) => {
                let by = self.object(source).map_or(PlayerId(0), |o| o.controller);
                self.mana_choices_of_ability(by, source, a)
            }
            _ => vec![],
        }
    }

    /// `mana_choices` for a mana ability `by` activates (rule 109.5: its
    /// "you"), whatever could pay its cost.
    pub(crate) fn mana_choices_of_ability(
        &self,
        by: PlayerId,
        source: ObjectId,
        ability: &crate::ability::ActivatedAbility,
    ) -> Vec<ManaType> {
        let paid = crate::engine::casting::objects_paying(self, by, source, ability, None);
        self.mana_choices_for(by, source, ability, &paid)
    }

    /// `mana_choices` for the mana ability itself, activated by `by`: what a replacement
    /// effect lets its player choose, if one does, else what it offers with
    /// its cost paid with `paid` (`casting::objects_paying`).
    pub(crate) fn mana_choices_for(
        &self,
        by: PlayerId,
        source: ObjectId,
        ability: &crate::ability::ActivatedAbility,
        paid: &[ObjectId],
    ) -> Vec<ManaType> {
        let replaced = self.replaced_mana_choices(by, source, ability);
        if replaced.is_empty() {
            self.mana_choices_of(by, source, &ability.effect, paid)
        } else {
            replaced
        }
    }

    /// Rules 106.12b / 605.3b: the types to choose among when a
    /// replacement effect has the permanent, tapped for mana, produce "mana
    /// of a color of your choice instead" (`Instead::ProducesType` with
    /// several options): chosen as the ability is activated, in place of
    /// any type or colors the ability itself has its player choose. Empty
    /// when no such effect applies.
    pub(crate) fn replaced_mana_choices(
        &self,
        by: PlayerId,
        source: ObjectId,
        ability: &crate::ability::ActivatedAbility,
    ) -> Vec<ManaType> {
        if !ability.mana_ability || !ability.costs.contains(&crate::ability::Cost::Tap) {
            return vec![];
        }
        let mut out: Vec<ManaType> =
            crate::engine::replacement::mana_replacements(self, source, by, true)
                .into_iter()
                .filter_map(|r| match r.change.instead {
                    crate::ability::Instead::ProducesType { options, .. } if options.len() > 1 => {
                        Some(options)
                    }
                    _ => None,
                })
                .flatten()
                .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Rules 605.3b / 106.12b: the types a mana ability itself has its
    /// player choose among where a replacement effect has them choose too
    /// (`mana_choices` lists that one's), if how much mana it makes depends
    /// on it ("devotion to that color"), the one making the most first;
    /// empty when its own choice makes no difference.
    pub(crate) fn own_mana_choices(
        &self,
        by: PlayerId,
        source: ObjectId,
        ability: &crate::ability::ActivatedAbility,
    ) -> Vec<ManaType> {
        let Some(crate::effect::ManaProduce::ChoiceCounted { options, count }) =
            ability.effect.mana_produced()
        else {
            return vec![];
        };
        if *count != Amount::DevotionToChosenColor
            || self.replaced_mana_choices(by, source, ability).is_empty()
        {
            return vec![];
        }
        let mut options = options.clone();
        options.sort_by_key(|m| {
            let devotion = m.color().map_or(0, |c| {
                self.evaluate_amount(&Amount::Devotion(vec![c]), by, Some(source))
            });
            std::cmp::Reverse(devotion)
        });
        options
    }

    /// Rules 105.1 / 106.1a: the types each mana of "N mana in any
    /// combination of [colors]" may be: `options`, narrowed to the colors
    /// among the objects matching `colors_of` when it's given ("of its
    /// colors"; colorless isn't a color, 105.2c). `colors_of` is already
    /// resolved for a resolving ability.
    pub(crate) fn combination_types(
        &self,
        options: &[ManaType],
        colors_of: Option<&crate::target::ObjectFilter>,
        by: Asker,
    ) -> Vec<ManaType> {
        let Some(filter) = colors_of else {
            return options.to_vec();
        };
        let colors: Vec<ManaType> = targets::matching_objects(self, filter, by)
            .into_iter()
            .filter_map(|o| self.characteristics_arc(o))
            .flat_map(|c| {
                c.colors
                    .iter()
                    .map(|c| ManaType::from_color(*c))
                    .collect::<Vec<_>>()
            })
            .collect();
        options
            .iter()
            .copied()
            .filter(|m| colors.contains(m))
            .collect()
    }

    /// `mana_choices` for the effect of a mana ability `by` controls, `paid`
    /// having paid its cost.
    pub(crate) fn mana_choices_of(
        &self,
        by: PlayerId,
        source: ObjectId,
        effect: &Effect,
        paid: &[ObjectId],
    ) -> Vec<ManaType> {
        use crate::effect::ManaProduce;
        match effect.mana_produced() {
            Some(ManaProduce::Choice { options, .. }) => options.clone(),
            Some(ManaProduce::ChoiceCounted { options, .. }) if options.len() > 1 => {
                options.clone()
            }
            Some(ManaProduce::ChoiceOrChosenColor { options }) => or_chosen_color(
                options,
                self.last_known_object(source).and_then(|o| o.chosen_color),
            ),
            Some(ManaProduce::CircledColors) => self.circled_mana(source),
            Some(mana @ ManaProduce::CouldProduce { .. }) => {
                self.could_produce_by(by, source, mana, paid)
            }
            _ => vec![],
        }
    }

    /// Rule 207.5: the mana of the colors circled on `source`.
    pub(crate) fn circled_mana(&self, source: ObjectId) -> Vec<ManaType> {
        self.characteristics_arc(source)
            .or_else(|| self.last_known_object(source).map(|o| o.card.clone()))
            .map(|c| {
                c.circled_colors
                    .iter()
                    .map(|c| ManaType::from_color(*c))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Rule 106.7: the types of mana `mana` ("any color that [filter] could
    /// produce") offers when `source`'s ability resolves now, `named` being
    /// the objects it is about when it isn't about those matching a filter.
    pub(crate) fn could_produce_by(
        &self,
        by: PlayerId,
        source: ObjectId,
        mana: &crate::effect::ManaProduce,
        named: &[ObjectId],
    ) -> Vec<ManaType> {
        let mut out = vec![];
        if let crate::effect::ManaProduce::CouldProduce {
            of, colors_only, ..
        } = mana
            && !matches!(of, crate::effect::Objects::Matching(_))
        {
            for id in named {
                // (Itself too: a land that untaps or sacrifices itself.)
                self.could_produce_into(*id, &mut vec![], &mut out);
            }
            out.retain(|m| !colors_only || *m != ManaType::Colorless);
            out.sort();
            out.dedup();
            return out;
        }
        let Some(mut obj) = self.object(source).cloned() else {
            return vec![];
        };
        // Rule 109.5: the ability's "you" is the player who activates it,
        // whoever controls the permanent.
        obj.controller = by;
        self.produced_by(
            &Effect::produce(mana.clone()),
            &obj,
            false,
            &mut vec![source],
            &mut out,
        );
        out.sort();
        out.dedup();
        out
    }

    /// Rule 609.4b: whether `player` may spend mana of any type to cast the
    /// card ("you can spend mana of any type to cast creature spells").
    pub fn any_mana_for_spell(&self, player: PlayerId, card: ObjectId) -> bool {
        let _layers = self.layer_session();
        // Rule 400.7h: the effect that let the card be cast also covers the
        // spell it becomes ("mana of any type can be spent to cast that
        // spell").
        self.permissions_to_play(player, card).any(|p| p.any_mana)
            || self.static_sources().any(|src| {
                self.active_statics(src).iter().any(|st| {
                    matches!(st, StaticAbility::AnyManaForSpells { spells }
                    if (src.controller == player || spells.is_for_any_player())
                        && targets::matches_paid_for(self, spells, card, Asker::new(player, Some(src.id))))
                })
            })
    }

    /// Rule 609.4b: whether a static ability lets `player` spend mana as
    /// though it were mana of any color to cast the card.
    pub(crate) fn any_color_for_spell(&self, player: PlayerId, card: ObjectId) -> bool {
        self.static_sources().any(|src| {
            self.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::AnyColorForSpells { spells }
                if (src.controller == player || spells.is_for_any_player())
                    && targets::matches_paid_for(self, spells, card, Asker::new(player, Some(src.id))))
            })
        })
    }
}
